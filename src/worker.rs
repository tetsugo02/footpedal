//! USB 通信を GUI スレッドから切り離すためのワーカースレッド。

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use hidapi::HidApi;

use crate::device::{self, DeviceState, Pedal};
use crate::protocol::Profile;

pub enum Command {
    Read,
    Write { profile: Profile, current: DeviceState },
}

pub enum Event {
    Connected(bool),
    Busy(bool),
    Log(String),
    ReadDone(Result<DeviceState, String>),
    WriteDone(Result<DeviceState, String>),
}

pub struct Worker {
    tx: Sender<Command>,
    rx: Receiver<Event>,
}

impl Worker {
    pub fn spawn(ctx: egui::Context) -> Worker {
        let (cmd_tx, cmd_rx) = channel::<Command>();
        let (ev_tx, ev_rx) = channel::<Event>();
        std::thread::Builder::new()
            .name("footpedal-usb".into())
            .spawn(move || run(cmd_rx, ev_tx, ctx))
            .expect("ワーカースレッドを起動できません");
        Worker { tx: cmd_tx, rx: ev_rx }
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.tx.send(cmd);
    }

    pub fn poll(&self) -> Vec<Event> {
        self.rx.try_iter().collect()
    }
}

fn run(rx: Receiver<Command>, tx: Sender<Event>, ctx: egui::Context) {
    let emit = |ev: Event| {
        let _ = tx.send(ev);
        ctx.request_repaint();
    };
    let mut api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            emit(Event::Log(format!("HID API を初期化できません: {e}")));
            return;
        }
    };
    let mut connected = None;
    loop {
        // 1 秒ごとに抜き差しを確認する
        let cmd = match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let now = device::is_connected(&mut api);
        if connected != Some(now) {
            connected = Some(now);
            emit(Event::Connected(now));
        }
        let Some(cmd) = cmd else { continue };

        emit(Event::Busy(true));
        match cmd {
            Command::Read => {
                let r = Pedal::open(&mut api).and_then(|p| p.read_all());
                emit(Event::ReadDone(r.map_err(|e| format!("{e:#}"))));
            }
            Command::Write { profile, current } => {
                let r = Pedal::open(&mut api).and_then(|p| {
                    p.write_profile(&profile, &current, &mut |line| emit(Event::Log(line)))
                });
                emit(Event::WriteDone(r.map_err(|e| format!("{e:#}"))));
            }
        }
        emit(Event::Busy(false));
    }
}
