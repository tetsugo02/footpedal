//! GUI (egui / eframe)。

use std::collections::VecDeque;

use egui::{Align, CornerRadius, Layout, Margin, RichText, Sense, Stroke, StrokeKind, vec2};

use crate::device::DeviceState;
use crate::keys;
use crate::protocol::{
    self, Action, KeyMode, MAX_TEXT_LEN, NUM_PEDALS, PEDAL_NAMES, Profile, Trigger, mouse_button,
};
use crate::ui_kit::{self as kit, KeySize, palette};
use crate::worker::{Command, Event, Worker};

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("フットペダル設定")
            .with_inner_size([1080.0, 820.0])
            .with_min_inner_size([820.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "footpedal",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx, true)))),
    )
}

/// ペダルの絵の大きさ。
const PEDAL_SIZE: egui::Vec2 = egui::vec2(104.0, 76.0);

/// ペダルが光っている時間 (秒)。
const FLASH_SECS: f64 = 0.8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    None,
    Key,
    Text,
    Mouse,
    Raw,
}

impl Kind {
    const OPTIONS: [(Kind, &'static str); 5] = [
        (Kind::Key, "キー"),
        (Kind::Text, "文字列"),
        (Kind::Mouse, "マウス"),
        (Kind::None, "なし"),
        (Kind::Raw, "詳細"),
    ];

    fn of(a: &Action) -> Kind {
        match a {
            Action::None => Kind::None,
            Action::Key { .. } => Kind::Key,
            Action::Text { .. } => Kind::Text,
            Action::Mouse { .. } => Kind::Mouse,
            Action::Raw { .. } => Kind::Raw,
        }
    }
}

enum Status {
    Info(String),
    Ok(String),
    Err(String),
}

pub struct App {
    /// USB ワーカー。テストでは None で、送ったコマンドは `sent` に溜まる。
    worker: Option<Worker>,
    pub(crate) sent: Vec<Command>,
    connected: bool,
    busy: bool,
    /// 最後に本体から読んだ内容。書き込みはこれがあるときだけ許す。
    device: Option<DeviceState>,
    /// 最後に本体から読んだ (または書き込んだ) 設定。抜いても残す。
    /// 編集中の内容がこれと違えば「本体に書き込んでいない変更」がある。
    baseline: Profile,
    /// 書き込み中か (この間はウィンドウを閉じさせない)。
    pub(crate) writing: bool,
    /// 編集中のプロファイル。
    pub(crate) edit: Profile,
    /// 生データ編集欄の文字列。
    raw_text: [String; NUM_PEDALS],
    /// キー取り込み中のペダル。
    pub(crate) capturing: Option<usize>,
    pub(crate) confirm_write: bool,
    /// 未書き込みの変更があるのに閉じようとしたときの確認。
    pub(crate) confirm_close: bool,
    /// 確認済みなので次の「閉じる」は止めない。
    pub(crate) allow_close: bool,
    status: Status,
    logs: Vec<String>,
    pub(crate) key_log: VecDeque<String>,
    test_text: String,
    font_ok: bool,
    /// 接続直後の自動読み込みで、編集中の内容を残すか。
    keep_edits_on_read: bool,
    show_log: bool,
    /// ペダルごとに、最後に踏まれたと判定した時刻。
    pub(crate) flash: [f64; NUM_PEDALS],
}

impl App {
    pub fn new(ctx: &egui::Context, with_worker: bool) -> App {
        let font_ok = crate::fonts::install(ctx);
        kit::apply_style(ctx);
        let mut app = App {
            worker: with_worker.then(|| Worker::spawn(ctx.clone())),
            sent: vec![],
            connected: false,
            busy: false,
            device: None,
            baseline: Profile::factory_default(),
            writing: false,
            raw_text: Default::default(),
            edit: Profile::factory_default(),
            capturing: None,
            confirm_write: false,
            confirm_close: false,
            allow_close: false,
            status: Status::Info("ペダルを探しています…".into()),
            logs: vec![],
            key_log: VecDeque::new(),
            test_text: String::new(),
            font_ok,
            keep_edits_on_read: false,
            show_log: false,
            flash: [f64::NEG_INFINITY; NUM_PEDALS],
        };
        app.sync_raw_text();
        app
    }

    fn log(&mut self, s: impl Into<String>) {
        self.logs.push(s.into());
        if self.logs.len() > 300 {
            self.logs.drain(..100);
        }
    }

    fn send(&mut self, cmd: Command) {
        match &self.worker {
            Some(w) => {
                self.busy = true;
                w.send(cmd);
            }
            None => self.sent.push(cmd),
        }
    }

    fn sync_raw_text(&mut self) {
        for i in 0..NUM_PEDALS {
            self.raw_text[i] = match self.edit.pedals[i].action.encode() {
                Ok(b) => protocol::hex(&b),
                Err(_) => String::new(),
            };
        }
    }

    fn set_edit(&mut self, p: Profile) {
        self.edit = p;
        self.capturing = None;
        self.sync_raw_text();
    }

    fn device_profile(&self) -> Option<Profile> {
        self.device.as_ref().map(|d| d.profile())
    }

    fn dirty_count(&self) -> usize {
        match self.device_profile() {
            Some(p) => (0..NUM_PEDALS).filter(|&i| p.pedals[i] != self.edit.pedals[i]).count(),
            None => 0,
        }
    }

    fn pedal_dirty(&self, i: usize) -> bool {
        self.device_profile().is_some_and(|p| p.pedals[i] != self.edit.pedals[i])
    }

    /// 本体に書き込んでいない変更があるか (抜いている間も含む)。
    fn has_unwritten_edits(&self) -> bool {
        self.edit != self.baseline
    }

    fn triggers_supported(&self) -> bool {
        self.device.as_ref().is_some_and(|d| d.triggers.is_some())
    }

    fn encode_errors(&self) -> Vec<String> {
        self.edit
            .pedals
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.action.encode().err().map(|e| format!("{}: {e}", PEDAL_NAMES[i])))
            .collect()
    }

    fn can_write(&self) -> bool {
        self.connected
            && !self.busy
            && self.device.is_some()
            && self.dirty_count() > 0
            && self.encode_errors().is_empty()
    }

    fn request_read(&mut self) {
        self.send(Command::Read);
    }

    fn request_write(&mut self) {
        let Some(current) = self.device.clone() else { return };
        self.status = Status::Info("書き込み中… ペダルを抜かないでください".into());
        self.writing = true;
        self.send(Command::Write { profile: self.edit.clone(), current });
    }

    pub(crate) fn apply_event(&mut self, ev: Event) {
        match ev {
            Event::Connected(true) => {
                self.connected = true;
                self.log("ペダルが接続されました");
                // 抜いている間に編集・読み込んだ内容は、本体の設定で上書きしない
                self.keep_edits_on_read = self.has_unwritten_edits();
                self.status = Status::Info("本体の設定を読み込んでいます…".into());
                self.request_read();
            }
            Event::Connected(false) => {
                self.connected = false;
                self.writing = false;
                self.device = None;
                self.log("ペダルが取り外されました");
                self.status = Status::Info("ペダルが見つかりません。USB に接続してください。".into());
            }
            Event::Busy(b) => self.busy = b,
            Event::Log(s) => self.log(s),
            Event::ReadDone(Ok(st)) => {
                self.log(format!("読み込み完了: {}", st.firmware));
                for (i, s) in st.slots.iter().enumerate() {
                    self.log(format!("  スロット {}: {}", i + 1, protocol::hex(s)));
                }
                if let Some(t) = &st.triggers {
                    self.log(format!("  トリガー: {}", protocol::hex(&t.0)));
                }
                self.baseline = st.profile();
                if self.keep_edits_on_read {
                    self.status = Status::Ok("本体の設定を読み込みました (編集中の内容はそのまま)".into());
                } else {
                    self.set_edit(st.profile());
                    self.status = Status::Ok("本体の設定を読み込みました".into());
                }
                self.keep_edits_on_read = false;
                self.device = Some(st);
            }
            Event::ReadDone(Err(e)) => {
                self.log(format!("読み込み失敗: {e}"));
                self.status = Status::Err(format!("読み込みに失敗しました: {e}"));
            }
            Event::WriteDone(Ok(st)) => {
                self.writing = false;
                self.baseline = st.profile();
                self.set_edit(st.profile());
                self.device = Some(st);
                self.status = Status::Ok("書き込みました。ペダルを踏んで確かめてください。".into());
            }
            Event::WriteDone(Err(e)) => {
                self.writing = false;
                self.log(format!("書き込み失敗: {e}"));
                self.status = Status::Err(format!("書き込みに失敗しました: {e}"));
                // 本体の状態が分からなくなったので読み直す
                self.keep_edits_on_read = true;
                self.request_read();
            }
        }
    }

    fn handle_events(&mut self) {
        let events = match &self.worker {
            Some(w) => w.poll(),
            None => vec![],
        };
        for ev in events {
            self.apply_event(ev);
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let (events, now) = ctx.input(|i| (i.events.clone(), i.time));
        for ev in events {
            let egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers, .. } = ev
            else {
                continue;
            };
            let code = keys::from_egui(physical_key.unwrap_or(key));
            let mods = keys::mods_from_egui(modifiers);
            if let Some(i) = self.capturing {
                if let Some(code) = code {
                    let mode = match &self.edit.pedals[i].action {
                        Action::Key { mode, .. } => *mode,
                        _ => KeyMode::Hold,
                    };
                    self.edit.pedals[i].action = Action::Key { modifiers: mods, key: code, mode };
                    self.capturing = None;
                }
                continue;
            }
            let name = code.map(keys::name).unwrap_or_else(|| format!("{key:?}"));
            self.key_log.push_front(format!("{}{}", keys::modifier_prefix(mods), name));
            self.key_log.truncate(10);
            // 割り当てと一致するペダルを光らせる
            for (i, p) in self.edit.pedals.iter().enumerate() {
                if let Action::Key { modifiers, key, .. } = p.action {
                    if Some(key) == code && keys::normalize_mods(modifiers) == mods {
                        self.flash[i] = now;
                    }
                }
            }
        }
    }

    // ───────────────────────── ヘッダー ─────────────────────────

    fn header(&mut self, ui: &mut egui::Ui) {
        let p = palette(ui);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("フットペダル設定").font(kit::bold(21.0)).color(p.text));
                ui.label(RichText::new("SANWA 400-MA179 · PCsensor FootSwitch").size(12.0).color(p.weak));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if kit::primary_button(ui, "本体に書き込み", self.can_write()).clicked() {
                    self.confirm_write = true;
                }
                if kit::ghost_button(ui, "再読み込み", self.connected && !self.busy).clicked() {
                    self.keep_edits_on_read = false;
                    self.request_read();
                }
                ui.add_space(4.0);
                if self.busy {
                    ui.spinner();
                }
                let (color, text) = match (&self.device, self.connected) {
                    (Some(d), true) => (p.ok, format!("接続中 · {}", d.firmware)),
                    (None, true) => (p.warn, "接続中 · 読み込み待ち".to_string()),
                    (_, false) => (p.err, "未接続".to_string()),
                };
                kit::status_pill(ui, color, &text);
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if kit::ghost_button(ui, "開く…", true).on_hover_text("プロファイル (JSON) を開く").clicked() {
                self.open_profile();
            }
            if kit::ghost_button(ui, "保存…", true).on_hover_text("編集中の設定を JSON に保存").clicked() {
                self.save_profile();
            }
            ui.add_space(6.0);
            if kit::ghost_button(ui, "工場出荷時に戻す", true)
                .on_hover_text("左から a / b / c に戻す (書き込みは別)")
                .clicked()
            {
                self.set_edit(Profile::factory_default());
            }
            if kit::ghost_button(ui, "変更を取り消す", self.dirty_count() > 0).clicked() {
                if let Some(pr) = self.device_profile() {
                    self.set_edit(pr);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let n = self.dirty_count();
                if n > 0 {
                    kit::badge(ui, &format!("未書き込みの変更 {n} 件"), p.warn, p.warn_soft);
                }
                let (color, msg) = match &self.status {
                    Status::Info(s) => (p.weak, s.as_str()),
                    Status::Ok(s) => (p.ok, s.as_str()),
                    Status::Err(s) => (p.err, s.as_str()),
                };
                ui.add(egui::Label::new(RichText::new(msg).color(color)).truncate());
            });
        });
    }

    fn open_profile(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("プロファイル (JSON)", &["json"]).pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|s| Profile::from_json(&s).map_err(|e| e.to_string()))
        {
            Ok(p) => {
                self.set_edit(p);
                self.status = Status::Info(format!(
                    "{} を開きました。「本体に書き込み」で反映されます。",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
            Err(e) => self.status = Status::Err(format!("プロファイルを開けません: {e}")),
        }
    }

    fn save_profile(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("プロファイル (JSON)", &["json"])
            .set_file_name("footpedal.json")
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, self.edit.to_json()) {
            Ok(()) => {
                self.status = Status::Ok(format!(
                    "{} に保存しました",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ))
            }
            Err(e) => self.status = Status::Err(format!("保存できません: {e}")),
        }
    }

    // ───────────────────────── ペダルのカード ─────────────────────────

    fn pedal_card(&mut self, ui: &mut egui::Ui, i: usize, now: f64) {
        let p = palette(ui);
        let dirty = self.pedal_dirty(i);
        kit::card(ui, dirty.then_some(p.warn), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(PEDAL_NAMES[i]).font(kit::bold(16.0)).color(p.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if dirty {
                        kit::badge(ui, "変更あり", p.warn, p.warn_soft);
                    }
                });
            });

            let glow = (1.0 - (now - self.flash[i]) / FLASH_SECS).clamp(0.0, 1.0) as f32;
            if glow > 0.0 {
                ui.ctx().request_repaint();
            }
            ui.horizontal(|ui| {
                kit::pedal(ui, PEDAL_SIZE, glow);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    self.preview(ui, i);
                });
            });
            ui.add_space(2.0);

            kit::section(ui, "動作");
            let kind = Kind::of(&self.edit.pedals[i].action);
            let mut new_kind = kind;
            ui.push_id(("kind", i), |ui| kit::segmented(ui, &mut new_kind, &Kind::OPTIONS));
            if new_kind != kind {
                self.change_kind(i, new_kind);
            }
            ui.add_space(4.0);

            match new_kind {
                Kind::Key => self.key_editor(ui, i),
                Kind::Text => self.text_editor(ui, i),
                Kind::Mouse => self.mouse_editor(ui, i),
                Kind::Raw => self.raw_editor(ui, i),
                Kind::None => {
                    ui.label(RichText::new("踏んでも何も入力しません。").color(p.weak));
                }
            }

            if self.triggers_supported() {
                ui.add_space(2.0);
                kit::section(ui, "反応するタイミング");
                ui.push_id(("trigger", i), |ui| {
                    kit::segmented(
                        ui,
                        &mut self.edit.pedals[i].trigger,
                        &[(Trigger::Press, "踏んだ時"), (Trigger::Release, "離した時")],
                    )
                });
            }

            ui.add_space(6.0);
            match self.edit.pedals[i].action.encode() {
                Ok(b) => {
                    ui.label(RichText::new(protocol::hex(&b)).monospace().size(10.5).color(p.weak))
                        .on_hover_text("本体に書き込むデータ");
                }
                Err(e) => {
                    egui::Frame::new()
                        .fill(p.err_soft)
                        .corner_radius(8)
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(e.to_string()).color(p.err));
                        });
                }
            }
        });
    }

    fn change_kind(&mut self, i: usize, kind: Kind) {
        self.capturing = None;
        self.edit.pedals[i].action = match kind {
            Kind::None => Action::None,
            Kind::Key => Action::Key { modifiers: 0, key: 0x04 + i as u8, mode: KeyMode::Hold },
            Kind::Text => Action::Text { text: String::new() },
            Kind::Mouse => Action::Mouse { buttons: mouse_button::LEFT, x: 0, y: 0, wheel: 0 },
            Kind::Raw => {
                let bytes = self.edit.pedals[i]
                    .action
                    .encode()
                    .unwrap_or_else(|_| vec![8, 1, 0, 0, 0, 0, 0, 0]);
                Action::Raw { bytes }
            }
        };
        self.sync_raw_text();
    }

    /// 割り当ての大きな表示 (ペダルの絵の右)。キーはキーキャップで描く。
    fn preview(&self, ui: &mut egui::Ui, i: usize) {
        let p = palette(ui);
        let h = PEDAL_SIZE.y;
        let centered_text = |ui: &mut egui::Ui, text: RichText| {
            ui.add_space(h / 2.0 - 13.0);
            ui.vertical_centered(|ui| {
                ui.add(egui::Label::new(text).truncate());
            });
        };
        match &self.edit.pedals[i].action {
            Action::Key { modifiers, key, mode } => {
                let mut caps = keys::modifier_symbols(*modifiers);
                if *key != 0 {
                    caps.push(keys::short_name(*key));
                }
                if caps.is_empty() {
                    centered_text(ui, RichText::new("なし").size(18.0).color(p.weak));
                } else {
                    ui.add_space(h / 2.0 - 23.0);
                    let note = (*mode == KeyMode::Tap).then_some("1 回");
                    kit::keycap_row(ui, &caps, KeySize::Large, note);
                }
            }
            Action::None => centered_text(ui, RichText::new("なし").size(18.0).color(p.weak)),
            Action::Text { text } => centered_text(
                ui,
                RichText::new(format!("\u{201c}{text}\u{201d}")).font(kit::bold(17.0)).color(p.accent),
            ),
            other => centered_text(ui, RichText::new(other.summary()).font(kit::bold(16.0)).color(p.accent)),
        }
    }

    fn key_editor(&mut self, ui: &mut egui::Ui, i: usize) {
        let p = palette(ui);
        let Action::Key { mut modifiers, mut key, mut mode } = self.edit.pedals[i].action.clone() else {
            return;
        };

        // キー取り込み欄 (左) と一覧 (右) を 1 行に並べる
        let capturing = self.capturing == Some(i);
        const LIST_W: f32 = 118.0;
        ui.horizontal(|ui| {
            let w = ui.available_width() - LIST_W - ui.spacing().item_spacing.x;
            let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
            let t = ui.input(|inp| inp.time);
            // 狭いときは短い文言にする
            let narrow = w < 150.0;
            let (idle, waiting) =
                if narrow { ("クリックで入力", "キーを押す…") } else { ("クリックしてキーを入力", "キーを押してください…") };
            let (fill, stroke, text, color) = if capturing {
                ui.ctx().request_repaint();
                let pulse = 0.55 + 0.45 * ((t * 5.0).sin() as f32 * 0.5 + 0.5);
                (p.accent_soft, Stroke::new(1.5_f32, p.accent.gamma_multiply(pulse)), waiting, p.accent)
            } else if resp.hovered() {
                (p.track_hover, Stroke::NONE, idle, p.text)
            } else {
                (p.track, Stroke::NONE, idle, p.weak)
            };
            ui.painter().rect(rect, CornerRadius::same(8), fill, stroke, StrokeKind::Inside);
            let galley = kit::fit_galley(ui, text, 13.0, rect.width() - 12.0, color);
            ui.painter_at(rect).galley(rect.center() - galley.size() / 2.0, galley, color);
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "キーを押して登録"));
            if resp.clicked() {
                if capturing {
                    self.capturing = None;
                } else {
                    ui.ctx().memory_mut(|m| {
                        if let Some(id) = m.focused() {
                            m.surrender_focus(id);
                        }
                    });
                    self.capturing = Some(i);
                }
            }

            ui.push_id(("keylist", i), |ui| {
                egui::ComboBox::from_id_salt("key")
                    .selected_text(if key == 0 { "修飾のみ".to_string() } else { keys::name(key) })
                    .width(LIST_W)
                    .show_ui(ui, |ui| {
                        ui.set_min_width(200.0);
                        ui.selectable_value(&mut key, 0, "(修飾キーのみ)");
                        for d in keys::KEYS {
                            ui.selectable_value(&mut key, d.code, d.name);
                        }
                    })
                    .response
                    .on_hover_text("一覧から選ぶ");
            });
        });
        if capturing {
            ui.label(
                RichText::new("⌘ などと一緒に押すと組み合わせで登録されます。もう一度クリックでやめる。")
                    .size(11.0)
                    .color(p.weak),
            );
        }

        kit::section(ui, "修飾キー");
        let labels = keys::modifier_labels();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (bit, label) in &labels[..4] {
                let mut on = modifiers & bit != 0;
                if kit::keycap_toggle(ui, &mut on, label).changed() {
                    modifiers ^= bit;
                }
            }
        });
        egui::CollapsingHeader::new(RichText::new("右側の修飾キー").size(12.0).color(p.weak))
            .id_salt(("rmods", i))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (bit, label) in &labels[4..] {
                        let mut on = modifiers & bit != 0;
                        if kit::keycap_toggle(ui, &mut on, label).changed() {
                            modifiers ^= bit;
                        }
                    }
                });
            });

        kit::section(ui, "押し方");
        ui.push_id(("mode", i), |ui| {
            kit::segmented(ui, &mut mode, &[(KeyMode::Hold, "押し続ける"), (KeyMode::Tap, "1 回だけ")])
        });

        self.edit.pedals[i].action = Action::Key { modifiers, key, mode };
    }

    fn text_editor(&mut self, ui: &mut egui::Ui, i: usize) {
        let p = palette(ui);
        let Action::Text { text } = &mut self.edit.pedals[i].action else { return };
        kit::section(ui, "入力する文字列");
        ui.add(
            egui::TextEdit::singleline(text)
                .hint_text("例: Hello")
                .font(egui::FontId::proportional(16.0))
                .margin(vec2(10.0, 8.0))
                .desired_width(f32::INFINITY)
                .char_limit(MAX_TEXT_LEN),
        );
        ui.horizontal(|ui| {
            ui.label(RichText::new("半角英数字と記号").size(11.0).color(p.weak));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("{} / {MAX_TEXT_LEN}", text.chars().count())).size(11.0).color(p.weak));
            });
        });
        ui.label(
            RichText::new("US 配列として送られるため、JIS 配列では一部の記号が別の文字になります。")
                .size(11.0)
                .color(p.weak),
        );
    }

    fn mouse_editor(&mut self, ui: &mut egui::Ui, i: usize) {
        let Action::Mouse { buttons, x, y, wheel } = &mut self.edit.pedals[i].action else { return };
        kit::section(ui, "ボタン");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (bit, label) in [
                (mouse_button::LEFT, "左クリック"),
                (mouse_button::MIDDLE, "中クリック"),
                (mouse_button::RIGHT, "右クリック"),
            ] {
                let mut on = *buttons & bit != 0;
                if kit::keycap_toggle(ui, &mut on, label).changed() {
                    *buttons ^= bit;
                }
            }
        });
        kit::section(ui, "移動・スクロール (-128〜127)");
        ui.horizontal_wrapped(|ui| {
            for (label, v) in [("X", x), ("Y", y), ("ホイール", wheel)] {
                ui.label(label);
                ui.add(egui::DragValue::new(v).range(-128..=127).speed(0.5));
                ui.add_space(6.0);
            }
        });
    }

    fn raw_editor(&mut self, ui: &mut egui::Ui, i: usize) {
        let p = palette(ui);
        kit::section(ui, "ペイロード (16 進数)");
        let resp = ui.add(
            egui::TextEdit::singleline(&mut self.raw_text[i])
                .font(egui::TextStyle::Monospace)
                .margin(vec2(8.0, 6.0))
                .desired_width(f32::INFINITY),
        );
        if resp.changed() {
            if let Ok(mut bytes) = protocol::parse_hex(&self.raw_text[i]) {
                if bytes.len() >= 2 {
                    bytes.resize(bytes.len().div_ceil(8).max(1) * 8, 0);
                    self.edit.pedals[i].action = Action::Raw { bytes };
                }
            }
        }
        if let Err(e) = protocol::parse_hex(&self.raw_text[i]) {
            ui.label(RichText::new(e).size(11.0).color(p.err));
        }
        ui.label(
            RichText::new(
                "1 バイト目は長さ、2 バイト目は種類 (01 キー / 81 キー 1 回 / 02 マウス / 04 文字列 / 07 メディアキー)。\
                 未確認の形式を試すためのものです。",
            )
            .size(11.0)
            .color(p.weak),
        );
        if let Action::Raw { bytes } = &self.edit.pedals[i].action {
            let decoded = Action::decode(bytes);
            if !matches!(decoded, Action::Raw { .. }) {
                ui.label(RichText::new(format!("解釈: {}", decoded.summary())).size(11.5));
            }
        }
    }

    // ───────────────────────── 下部 ─────────────────────────

    fn footer(&mut self, ui: &mut egui::Ui) {
        let p = palette(ui);
        ui.horizontal(|ui| {
            ui.label(RichText::new("入力テスト").font(kit::bold(13.5)).color(p.text));
            ui.add(
                egui::TextEdit::singleline(&mut self.test_text)
                    .hint_text("クリックしてからペダルを踏む")
                    .margin(vec2(8.0, 6.0))
                    .desired_width(280.0),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if kit::ghost_button(ui, "通信ログ", true).clicked() {
                    self.show_log = !self.show_log;
                }
                if kit::ghost_button(ui, "クリア", !self.key_log.is_empty() || !self.test_text.is_empty()).clicked() {
                    self.key_log.clear();
                    self.test_text.clear();
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space(4.0);
                    if self.key_log.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new("ペダルを踏むと、届いたキーがここに並びます").size(12.5).color(p.weak),
                            )
                            .truncate(),
                        );
                    } else {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for k in self.key_log.iter() {
                            if ui.available_width() < 60.0 {
                                break;
                            }
                            kit::keycap(ui, k, KeySize::Small);
                        }
                    }
                });
            });
        });
    }

    fn log_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_log;
        egui::Window::new("通信ログ")
            .open(&mut open)
            .default_size([560.0, 300.0])
            .collapsible(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
                    for l in &self.logs {
                        ui.label(RichText::new(l).monospace().size(11.5));
                    }
                });
            });
        self.show_log = open;
    }

    fn disconnected_banner(&self, ui: &mut egui::Ui) {
        let p = palette(ui);
        egui::Frame::new()
            .fill(p.accent_soft)
            .corner_radius(12)
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("ペダルが接続されていません").strong().color(p.text));
                ui.label(
                    RichText::new(
                        "USB に挿すと自動で本体の設定を読み込みます。接続前でも設定を作って保存しておけます。",
                    )
                    .size(12.5)
                    .color(p.weak),
                );
            });
        ui.add_space(10.0);
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_write {
            return;
        }
        let frame = egui::Frame::popup(&ctx.style()).inner_margin(Margin::same(24)).corner_radius(16);
        let modal = egui::Modal::new(egui::Id::new("confirm-write")).frame(frame).show(ctx, |ui| {
            let p = palette(ui);
            ui.set_width(440.0);
            ui.label(RichText::new("本体メモリに書き込みますか？").font(kit::bold(18.0)));
            ui.add_space(8.0);
            let before = self.device_profile();
            egui::Grid::new("diff").num_columns(4).spacing(vec2(14.0, 8.0)).show(ui, |ui| {
                for i in 0..NUM_PEDALS {
                    let changed = before.as_ref().is_some_and(|b| b.pedals[i] != self.edit.pedals[i]);
                    let old = before.as_ref().map(|b| b.pedals[i].action.summary()).unwrap_or_default();
                    let new = self.edit.pedals[i].action.summary();
                    ui.label(RichText::new(PEDAL_NAMES[i]).color(p.weak));
                    ui.label(RichText::new(old).color(if changed { p.weak } else { p.text }));
                    ui.label(RichText::new(if changed { "→" } else { "" }).color(p.weak));
                    ui.label(if changed {
                        RichText::new(new).strong().color(p.accent)
                    } else {
                        RichText::new("変更なし").color(p.weak)
                    });
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
            ui.label(RichText::new("数秒かかります。その間はペダルを抜かないでください。").size(12.5).color(p.weak));
            ui.add_space(10.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if kit::primary_button(ui, "書き込む", true).clicked() {
                    self.confirm_write = false;
                    self.request_write();
                }
                if kit::ghost_button(ui, "キャンセル", true).clicked() {
                    self.confirm_write = false;
                }
            });
        });
        if modal.should_close() {
            self.confirm_write = false;
        }
    }

    /// ウィンドウを閉じようとしたとき。閉じるのを止めるなら true。
    pub(crate) fn on_close_requested(&mut self) -> bool {
        if self.writing {
            self.status = Status::Err("書き込み中です。終わるまで閉じないでください。".into());
            return true;
        }
        if self.allow_close || !self.has_unwritten_edits() {
            return false;
        }
        self.confirm_write = false;
        self.confirm_close = true;
        true
    }

    fn close_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_close {
            return;
        }
        let frame = egui::Frame::popup(&ctx.style()).inner_margin(Margin::same(24)).corner_radius(16);
        let modal = egui::Modal::new(egui::Id::new("confirm-close")).frame(frame).show(ctx, |ui| {
            let p = palette(ui);
            ui.set_width(400.0);
            ui.label(RichText::new("本体に書き込んでいない変更があります").font(kit::bold(18.0)));
            ui.add_space(8.0);
            ui.label(
                RichText::new("このまま閉じると、編集した割り当ては失われます。")
                    .size(12.5)
                    .color(p.weak),
            );
            ui.add_space(14.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if kit::primary_button(ui, "閉じる", true).clicked() {
                    self.confirm_close = false;
                    self.allow_close = true;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if kit::ghost_button(ui, "キャンセル", true).clicked() {
                    self.confirm_close = false;
                }
            });
        });
        if modal.should_close() {
            self.confirm_close = false;
        }
    }

    pub fn ui(&mut self, ctx: &egui::Context) {
        self.handle_events();
        if ctx.input(|i| i.viewport().close_requested()) && self.on_close_requested() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        self.handle_keys(ctx);
        let p = if ctx.style().visuals.dark_mode { kit::DARK } else { kit::LIGHT };
        let now = ctx.input(|i| i.time);

        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::new().fill(p.header).inner_margin(Margin { left: 22, right: 22, top: 14, bottom: 12 }))
            .show(ctx, |ui| {
                if !self.font_ok {
                    ui.label(
                        RichText::new(
                            "Japanese font not found. Install a CJK font (e.g. fonts-noto-cjk) to display this UI correctly.",
                        )
                        .color(p.err),
                    );
                }
                self.header(ui);
            });

        egui::TopBottomPanel::bottom("footer")
            .frame(egui::Frame::new().fill(p.header).inner_margin(Margin { left: 22, right: 22, top: 10, bottom: 12 }))
            .show(ctx, |ui| self.footer(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::symmetric(22, 18)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    if !self.connected {
                        self.disconnected_banner(ui);
                    }
                    ui.columns(NUM_PEDALS, |cols| {
                        for (i, col) in cols.iter_mut().enumerate() {
                            col.spacing_mut().item_spacing.y = 8.0;
                            self.pedal_card(col, i, now);
                        }
                    });
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(
                            "設定はペダル本体のメモリに保存されます。書き込んだあとはこのアプリを閉じても、\
                             別の Mac / Linux / Windows に挿しても同じ割り当てで動きます。",
                        )
                        .size(11.5)
                        .color(p.weak),
                    );
                });
            });

        self.confirm_dialog(ctx);
        self.close_dialog(ctx);
        self.log_window(ctx);
        // 抜き差し検出のため定期的に再描画する
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }
}

