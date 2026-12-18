//! 実機との通信 (hidapi)。macOS と Linux で同じコードが動く。

use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use hidapi::{DeviceInfo, HidApi, HidDevice};

use crate::protocol::{self, Action, NUM_PEDALS, Profile, REPORT_LEN, Trigger, TriggerBlock, cmd};

/// 送信の間隔。詰めて送ると本体が取りこぼす。
const WRITE_GAP: Duration = Duration::from_millis(30);
/// 応答待ちの時間。
const READ_TIMEOUT_MS: i32 = 500;

/// 本体から読み出した内容。
#[derive(Debug, Clone)]
pub struct DeviceState {
    pub firmware: String,
    /// スロットごとの生ペイロード。
    pub slots: [Vec<u8>; NUM_PEDALS],
    /// トリガーブロック (対応していない場合は None)。
    pub triggers: Option<TriggerBlock>,
}

impl DeviceState {
    pub fn profile(&self) -> Profile {
        Profile {
            pedals: std::array::from_fn(|i| protocol::PedalConfig {
                action: Action::decode(&self.slots[i]),
                trigger: self.triggers.as_ref().map(|t| t.get(i)).unwrap_or(Trigger::Press),
            }),
        }
    }
}

/// 設定用インターフェース (Interface 1) を探す。
fn find_config_interface(api: &HidApi) -> Option<&DeviceInfo> {
    let candidates: Vec<&DeviceInfo> = api
        .device_list()
        .filter(|d| d.vendor_id() == protocol::VID && d.product_id() == protocol::PID)
        .collect();
    candidates
        .iter()
        .find(|d| d.interface_number() == 1)
        // 古い hidapi では macOS で interface_number が -1 になるので、Usage で見分ける
        .or_else(|| candidates.iter().find(|d| d.usage_page() == 0x01 && d.usage() == 0x00))
        .copied()
}

/// ペダルが接続されているか (設定用インターフェースが見えるか)。
pub fn is_connected(api: &mut HidApi) -> bool {
    if api.refresh_devices().is_err() {
        return false;
    }
    find_config_interface(api).is_some()
}

pub struct Pedal {
    dev: HidDevice,
}

impl Pedal {
    pub fn open(api: &mut HidApi) -> Result<Pedal> {
        api.refresh_devices().context("USB デバイスの一覧を取得できません")?;
        let info = find_config_interface(api).ok_or_else(|| {
            anyhow!("フットペダル (USB {:04x}:{:04x}) が見つかりません", protocol::VID, protocol::PID)
        })?;
        let dev = info.open_device(api).map_err(|e| {
            let hint = if cfg!(target_os = "linux") {
                "\nLinux では udev ルール (packaging/linux/70-footpedal.rules) を入れるか、sudo で実行してください。"
            } else if cfg!(target_os = "macos") {
                "\n「システム設定 > プライバシーとセキュリティ > 入力監視」でこのアプリ (またはターミナル) を許可してください。"
            } else {
                ""
            };
            anyhow!("ペダルを開けません: {e}{hint}")
        })?;
        Ok(Pedal { dev })
    }

    /// 8 バイトのコマンドを送る。Report ID なしのデバイスなので先頭に 0x00 を付ける。
    fn send(&self, data: &[u8]) -> Result<()> {
        debug_assert_eq!(data.len(), REPORT_LEN);
        let mut buf = [0u8; REPORT_LEN + 1];
        buf[1..].copy_from_slice(data);
        self.dev.write(&buf).context("ペダルへの送信に失敗しました")?;
        sleep(WRITE_GAP);
        Ok(())
    }

    /// 入力レポートを 1 つ読む。タイムアウトなら None。
    fn recv(&self, timeout_ms: i32) -> Result<Option<[u8; REPORT_LEN]>> {
        let mut buf = [0u8; REPORT_LEN];
        let n = self.dev.read_timeout(&mut buf, timeout_ms).context("ペダルからの受信に失敗しました")?;
        Ok(if n == 0 { None } else { Some(buf) })
    }

    /// 溜まっている古い入力レポートを捨てる。
    fn drain(&self) -> Result<()> {
        let start = Instant::now();
        while self.recv(0)?.is_some() {
            if start.elapsed() > Duration::from_secs(1) {
                break;
            }
        }
        Ok(())
    }

    /// 先頭バイトが全体の長さを表す応答を読む (スロット・トリガー)。
    fn query_with_len(&self, command: &[u8; 8]) -> Result<Vec<u8>> {
        self.drain()?;
        self.send(command)?;
        let first = self
            .recv(READ_TIMEOUT_MS)?
            .ok_or_else(|| anyhow!("ペダルから応答がありません (コマンド {})", protocol::hex(command)))?;
        let len = (first[0] as usize).max(REPORT_LEN);
        let mut out = first.to_vec();
        while out.len() < len {
            match self.recv(READ_TIMEOUT_MS)? {
                Some(r) => out.extend_from_slice(&r),
                None => bail!("応答が途中で途切れました (受信 {} / {} バイト)", out.len(), len),
            }
        }
        Ok(out)
    }

    pub fn read_firmware(&self) -> Result<String> {
        self.drain()?;
        self.send(&cmd::READ_FIRMWARE)?;
        let mut bytes = vec![];
        let mut timeout = READ_TIMEOUT_MS;
        // NUL 埋めの ASCII が最大 4 レポートで返る
        for _ in 0..4 {
            match self.recv(timeout)? {
                Some(r) => bytes.extend_from_slice(&r),
                None => break,
            }
            timeout = 150;
        }
        if bytes.is_empty() {
            bail!("ファームウェア ID の応答がありません");
        }
        let s: String = bytes
            .iter()
            .take_while(|&&b| b != 0)
            .filter(|b| b.is_ascii_graphic() || **b == b' ')
            .map(|&b| b as char)
            .collect();
        Ok(s.trim().to_string())
    }

    pub fn read_slot(&self, slot: u8) -> Result<Vec<u8>> {
        self.query_with_len(&cmd::read_slot(slot))
            .with_context(|| format!("スロット {slot} を読み出せません"))
    }

    pub fn read_triggers(&self) -> Result<TriggerBlock> {
        let bytes = self.query_with_len(&cmd::READ_TRIGGERS)?;
        TriggerBlock::parse(&bytes)
            .ok_or_else(|| anyhow!("トリガーの応答を解釈できません: {}", protocol::hex(&bytes)))
    }

    pub fn read_all(&self) -> Result<DeviceState> {
        let firmware = self.read_firmware()?;
        let mut slots: [Vec<u8>; NUM_PEDALS] = Default::default();
        for (i, s) in slots.iter_mut().enumerate() {
            *s = self.read_slot(i as u8 + 1)?;
        }
        let triggers = if protocol::supports_triggers(&firmware) {
            Some(self.read_triggers()?)
        } else {
            None
        };
        Ok(DeviceState { firmware, slots, triggers })
    }

    /// プロファイルを本体メモリに書き込み、読み戻して確認する。
    ///
    /// `current` は直前に読み出した本体の状態。トリガーブロックの未使用部分を保つのに使う。
    /// `log` には進行状況が 1 行ずつ渡される。
    pub fn write_profile(
        &self,
        profile: &Profile,
        current: &DeviceState,
        log: &mut dyn FnMut(String),
    ) -> Result<DeviceState> {
        // 先にすべて符号化して、途中で失敗しないことを確かめる
        let mut payloads = vec![];
        for (i, p) in profile.pedals.iter().enumerate() {
            let enc = p
                .action
                .encode()
                .map_err(|e| anyhow!("{}: {e}", protocol::PEDAL_NAMES[i]))?;
            payloads.push(enc);
        }
        let triggers: [Trigger; NUM_PEDALS] = std::array::from_fn(|i| profile.pedals[i].trigger);
        let new_triggers = current.triggers.as_ref().map(|t| t.with(&triggers));
        let triggers_changed = new_triggers.is_some() && new_triggers != current.triggers;
        if current.triggers.is_none() && triggers.iter().any(|t| *t != Trigger::Press) {
            bail!("このファームウェアは「離した時」のトリガー設定に対応していません");
        }

        log("書き込み開始".into());
        self.drain()?;
        self.send(&cmd::BEGIN_WRITE)?;
        sleep(Duration::from_millis(1000));

        for (i, payload) in payloads.iter().enumerate() {
            let slot = i as u8 + 1;
            log(format!("スロット {slot} ← {}", protocol::hex(payload)));
            self.send(&cmd::write_slot(slot, payload[0]))?;
            for chunk in payload.chunks(REPORT_LEN) {
                self.send(chunk)?;
            }
        }

        if let (true, Some(tb)) = (triggers_changed, &new_triggers) {
            log(format!("トリガー ← {}", protocol::hex(&tb.0)));
            self.send(&cmd::write_triggers(tb.0.len() as u8))?;
            sleep(Duration::from_millis(200));
            for chunk in tb.padded().chunks(REPORT_LEN) {
                self.send(chunk)?;
            }
        }

        sleep(Duration::from_millis(500));
        log("読み戻して確認中".into());
        let after = self.read_all()?;

        let mut errors = vec![];
        for (i, payload) in payloads.iter().enumerate() {
            let len = (payload[0] as usize).max(REPORT_LEN).min(payload.len());
            let got = &after.slots[i];
            if got.len() < len || got[..len] != payload[..len] {
                errors.push(format!(
                    "{}: 書いた値 {} / 読み戻した値 {}",
                    protocol::PEDAL_NAMES[i],
                    protocol::hex(&payload[..len]),
                    protocol::hex(got)
                ));
            }
        }
        if let Some(tb) = &new_triggers {
            if after.triggers.as_ref() != Some(tb) {
                errors.push(format!(
                    "トリガー: 書いた値 {} / 読み戻した値 {}",
                    protocol::hex(&tb.0),
                    after.triggers.as_ref().map(|t| protocol::hex(&t.0)).unwrap_or_default()
                ));
            }
        }
        if !errors.is_empty() {
            bail!("書き込み後の確認で不一致がありました:\n{}", errors.join("\n"));
        }
        log("書き込み完了 (読み戻しで一致を確認)".into());
        Ok(after)
    }
}
