//! PCsensor FootSwitch (USB 3553:b001, SANWA 400-MA179 の中身) の設定プロトコル。
//!
//! 設定は Interface 1 の 8 バイト出力/入力レポート (Report ID なし) でやり取りする。
//! ここでは入出力を伴わない符号化・復号だけを扱う。実際の送受信は `device.rs`。
//!
//! 参考: rgerganov/footswitch (MIT), thekdence/treadle-footswitch docs/PROTOCOL.md

use serde::{Deserialize, Serialize};

use crate::keys;

pub const VID: u16 = 0x3553;
pub const PID: u16 = 0xB001;
pub const REPORT_LEN: usize = 8;
pub const NUM_PEDALS: usize = 3;

/// ペダルの名前 (左から)。
pub const PEDAL_NAMES: [&str; NUM_PEDALS] = ["左ペダル", "中央ペダル", "右ペダル"];

pub mod cmd {
    /// ファームウェア ID の読み出し。
    pub const READ_FIRMWARE: [u8; 8] = [0x01, 0x83, 0x08, 0, 0, 0, 0, 0];
    /// トリガー (押した時/離した時) の読み出し。
    pub const READ_TRIGGERS: [u8; 8] = [0x01, 0x86, 0, 0, 0, 0, 0, 0];
    /// 書き込み開始 (rgerganov/footswitch と同じ)。
    pub const BEGIN_WRITE: [u8; 8] = [0x01, 0x80, 0x08, 0, 0, 0, 0, 0];

    /// スロット (1 始まり) の読み出し。
    pub fn read_slot(slot: u8) -> [u8; 8] {
        [0x01, 0x82, 0x08, slot, 0, 0, 0, 0]
    }

    /// スロット (1 始まり) の書き込みヘッダ。`len` はペイロード長。
    pub fn write_slot(slot: u8, len: u8) -> [u8; 8] {
        [0x01, 0x81, len, slot, 0, 0, 0, 0]
    }

    /// トリガーブロックの書き込みヘッダ。`len` はブロック長 (長さバイト自身を含む)。
    pub fn write_triggers(len: u8) -> [u8; 8] {
        [0x01, 0x85, len, 0, 0, 0, 0, 0]
    }
}

mod ty {
    pub const NONE: u8 = 0x00;
    pub const KEY_HOLD: u8 = 0x01;
    pub const KEY_TAP: u8 = 0x81;
    pub const MOUSE: u8 = 0x02;
    pub const TEXT: u8 = 0x04;
}

/// 文字列モードの最大文字数。
pub const MAX_TEXT_LEN: usize = 38;

/// キーを押し続けるか、1 回だけ押すか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum KeyMode {
    /// 踏んでいる間押し続ける (OS のキーリピートが効く)。Sanwa のソフトでいう「継続」。
    #[default]
    Hold,
    /// 1 回だけ押して離す。Sanwa のソフトでいう「一時」。
    Tap,
}

/// ペダル 1 つに割り当てる動作。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    /// 何もしない。
    None,
    /// キー (修飾キーのみも可)。
    Key { modifiers: u8, key: u8, mode: KeyMode },
    /// マウスのボタンと移動。
    Mouse { buttons: u8, x: i8, y: i8, wheel: i8 },
    /// 文字列の入力 (ASCII、US 配列前提)。
    Text { text: String },
    /// このアプリが解釈しない形式。読んだバイト列をそのまま保持する (先頭は長さバイト)。
    Raw { bytes: Vec<u8> },
}

impl Default for Action {
    fn default() -> Self {
        Action::None
    }
}

pub mod mouse_button {
    pub const LEFT: u8 = 0x01;
    pub const RIGHT: u8 = 0x02;
    pub const MIDDLE: u8 = 0x04;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    TextTooLong(usize),
    UnsupportedChar(char),
    EmptyText,
    BadRaw(String),
}

impl std::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EncodeError::TextTooLong(n) => {
                write!(f, "文字列は {MAX_TEXT_LEN} 文字までです (現在 {n} 文字)")
            }
            EncodeError::UnsupportedChar(c) => {
                write!(f, "「{c}」は入力できません (半角英数字と記号のみ)")
            }
            EncodeError::EmptyText => write!(f, "文字列が空です"),
            EncodeError::BadRaw(s) => write!(f, "生データが不正です: {s}"),
        }
    }
}

impl std::error::Error for EncodeError {}

impl Action {
    /// 工場出荷時の割り当て (左から a / b / c)。
    pub fn factory_default(pedal: usize) -> Action {
        Action::Key { modifiers: 0, key: 0x04 + pedal as u8, mode: KeyMode::Hold }
    }

    /// 本体に書き込むペイロード (8 バイト単位に 0 埋め)。先頭バイトは有効長。
    pub fn encode(&self) -> Result<Vec<u8>, EncodeError> {
        let mut out = match self {
            // 空のスロットは「キーなしのキー割り当て」として書く (Treadle と同じ)。
            Action::None => vec![8, ty::KEY_HOLD, 0, 0, 0, 0, 0, 0],
            Action::Key { modifiers, key, mode } => {
                let t = match mode {
                    KeyMode::Hold => ty::KEY_HOLD,
                    KeyMode::Tap => ty::KEY_TAP,
                };
                vec![8, t, *modifiers, *key, 0, 0, 0, 0]
            }
            Action::Mouse { buttons, x, y, wheel } => {
                vec![8, ty::MOUSE, 0, 0, *buttons, *x as u8, *y as u8, *wheel as u8]
            }
            Action::Text { text } => {
                let n = text.chars().count();
                if n == 0 {
                    return Err(EncodeError::EmptyText);
                }
                if n > MAX_TEXT_LEN {
                    return Err(EncodeError::TextTooLong(n));
                }
                let mut v = vec![(2 + n) as u8, ty::TEXT];
                for ch in text.chars() {
                    v.push(keys::encode_char(ch).ok_or(EncodeError::UnsupportedChar(ch))?);
                }
                v
            }
            Action::Raw { bytes } => {
                if bytes.len() < 2 {
                    return Err(EncodeError::BadRaw("2 バイト以上必要です".into()));
                }
                let len = bytes[0] as usize;
                if len < 2 || len > bytes.len().max(8) || len > 48 {
                    return Err(EncodeError::BadRaw(format!(
                        "先頭の長さバイト ({len}) がデータ長 ({}) と合いません",
                        bytes.len()
                    )));
                }
                bytes.clone()
            }
        };
        let padded = out.len().div_ceil(REPORT_LEN).max(1) * REPORT_LEN;
        out.resize(padded, 0);
        Ok(out)
    }

    /// 本体から読んだペイロードを解釈する。解釈できない形式は `Raw` にする。
    pub fn decode(payload: &[u8]) -> Action {
        let raw = || {
            let len = payload.first().map(|&l| l as usize).unwrap_or(0);
            let keep = len.clamp(REPORT_LEN, payload.len().max(REPORT_LEN)).min(payload.len());
            Action::Raw { bytes: payload[..keep].to_vec() }
        };
        if payload.len() < REPORT_LEN {
            return raw();
        }
        let p = payload;
        match p[1] {
            ty::NONE => Action::None,
            ty::KEY_HOLD | ty::KEY_TAP if p[0] == 8 && p[4..8].iter().all(|&b| b == 0) => {
                if p[2] == 0 && p[3] == 0 {
                    return Action::None;
                }
                let mode = if p[1] == ty::KEY_TAP { KeyMode::Tap } else { KeyMode::Hold };
                Action::Key { modifiers: p[2], key: p[3], mode }
            }
            ty::MOUSE if p[0] == 8 && p[2] == 0 && p[3] == 0 => Action::Mouse {
                buttons: p[4],
                x: p[5] as i8,
                y: p[6] as i8,
                wheel: p[7] as i8,
            },
            ty::TEXT => {
                let len = p[0] as usize;
                if len < 2 || len > p.len() {
                    return raw();
                }
                let mut text = String::new();
                for &b in &p[2..len] {
                    match keys::decode_char(b) {
                        Some(ch) => text.push(ch),
                        None => return raw(),
                    }
                }
                Action::Text { text }
            }
            _ => raw(),
        }
    }

    /// 1 行の説明 (例: "⌘C（押し続ける）")。
    pub fn summary(&self) -> String {
        match self {
            Action::None => "なし".into(),
            Action::Key { modifiers, key, mode } => {
                let m = keys::modifier_prefix(*modifiers);
                let k = if *key == 0 { String::new() } else { keys::name(*key) };
                let body = if k.is_empty() {
                    m.trim_end_matches('+').to_string()
                } else {
                    format!("{m}{k}")
                };
                let body = if body.is_empty() { "なし".into() } else { body };
                match mode {
                    KeyMode::Hold => body,
                    KeyMode::Tap => format!("{body}（1 回）"),
                }
            }
            Action::Mouse { buttons, x, y, wheel } => {
                let mut parts = vec![];
                for (b, n) in [
                    (mouse_button::LEFT, "左クリック"),
                    (mouse_button::RIGHT, "右クリック"),
                    (mouse_button::MIDDLE, "中クリック"),
                ] {
                    if buttons & b != 0 {
                        parts.push(n.to_string());
                    }
                }
                if *x != 0 || *y != 0 {
                    parts.push(format!("移動 ({x}, {y})"));
                }
                if *wheel != 0 {
                    parts.push(format!("ホイール {wheel}"));
                }
                if parts.is_empty() { "マウス（動作なし）".into() } else { parts.join(" + ") }
            }
            Action::Text { text } => format!("文字列 \"{text}\""),
            Action::Raw { bytes } => format!("未対応の形式（{}）", hex(bytes)),
        }
    }
}

/// トリガー: 踏んだ時に発火するか、離した時に発火するか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Trigger {
    #[default]
    Press,
    Release,
}

/// 本体のトリガーブロック。先頭が長さ (自身を含む)、以降スロットごとに 1 = 押下, 0 = 解放。
/// 400-MA179 (V5.3) は 3 ペダルでも 16 バイトのブロックを返すので、未使用部分も保持して書き戻す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerBlock(pub Vec<u8>);

impl TriggerBlock {
    pub fn parse(bytes: &[u8]) -> Option<TriggerBlock> {
        let len = *bytes.first()? as usize;
        if len < 1 + NUM_PEDALS || len > bytes.len() {
            return None;
        }
        Some(TriggerBlock(bytes[..len].to_vec()))
    }

    pub fn get(&self, pedal: usize) -> Trigger {
        if self.0.get(1 + pedal).copied().unwrap_or(1) == 0 {
            Trigger::Release
        } else {
            Trigger::Press
        }
    }

    pub fn with(&self, triggers: &[Trigger; NUM_PEDALS]) -> TriggerBlock {
        let mut b = self.0.clone();
        for (i, t) in triggers.iter().enumerate() {
            b[1 + i] = match t {
                Trigger::Press => 1,
                Trigger::Release => 0,
            };
        }
        TriggerBlock(b)
    }

    /// 書き込み用に 8 バイト単位へ 0 埋めしたもの。
    pub fn padded(&self) -> Vec<u8> {
        let mut v = self.0.clone();
        v.resize(v.len().div_ceil(REPORT_LEN) * REPORT_LEN, 0);
        v
    }
}

/// ペダル 1 つの設定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PedalConfig {
    pub action: Action,
    #[serde(default)]
    pub trigger: Trigger,
}

/// ペダル 3 つ分の設定 (プロファイル)。JSON で保存できる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub pedals: [PedalConfig; NUM_PEDALS],
}

impl Profile {
    pub fn factory_default() -> Profile {
        Profile {
            pedals: std::array::from_fn(|i| PedalConfig {
                action: Action::factory_default(i),
                trigger: Trigger::Press,
            }),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("Profile は常に JSON にできる")
    }

    pub fn from_json(s: &str) -> Result<Profile, serde_json::Error> {
        serde_json::from_str(s)
    }
}

/// ファームウェア ID (例: "400-MA179_V5.3") からバージョンを取り出す。
pub fn firmware_version(id: &str) -> Option<(u32, u32)> {
    let v = &id[id.rfind("_V").or_else(|| id.rfind("_v"))? + 2..];
    let mut it = v.split('.');
    let major = it.next()?.trim().parse().ok()?;
    let minor = it.next().map(|m| m.trim().parse().unwrap_or(0)).unwrap_or(0);
    Some((major, minor))
}

/// トリガー設定に対応しているか (V3.4 より新しいファームウェア)。
pub fn supports_triggers(firmware: &str) -> bool {
    firmware_version(firmware).is_some_and(|v| v > (3, 4))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
}

pub fn parse_hex(s: &str) -> Result<Vec<u8>, String> {
    s.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
        .map(|t| {
            let t = t.trim_start_matches("0x").trim_start_matches("0X");
            u8::from_str_radix(t, 16).map_err(|_| format!("「{t}」は 16 進数ではありません"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_factory_defaults_read_from_device() {
        // 実機 (400-MA179_V5.3) から読んだ値
        let a = Action::decode(&[0x08, 0x01, 0x00, 0x04, 0, 0, 0, 0]);
        assert_eq!(a, Action::Key { modifiers: 0, key: 0x04, mode: KeyMode::Hold });
        assert_eq!(a.summary(), "A");
    }

    #[test]
    fn key_roundtrip() {
        let a = Action::Key { modifiers: keys::modifier::L_GUI, key: 0x06, mode: KeyMode::Tap };
        let enc = a.encode().unwrap();
        assert_eq!(enc, vec![0x08, 0x81, 0x08, 0x06, 0, 0, 0, 0]);
        assert_eq!(Action::decode(&enc), a);
    }

    #[test]
    fn modifier_only_key() {
        let a = Action::Key { modifiers: keys::modifier::L_SHIFT, key: 0, mode: KeyMode::Hold };
        assert_eq!(Action::decode(&a.encode().unwrap()), a);
    }

    #[test]
    fn none_is_written_as_empty_key() {
        let enc = Action::None.encode().unwrap();
        assert_eq!(enc, vec![0x08, 0x01, 0, 0, 0, 0, 0, 0]);
        assert_eq!(Action::decode(&enc), Action::None);
        assert_eq!(Action::decode(&[0x08, 0x00, 0, 0, 0, 0, 0, 0]), Action::None);
    }

    #[test]
    fn mouse_matches_footswitch_layout() {
        // footswitch: data[4] = ボタン, data[5..8] = X/Y/W (符号付き)
        let a = Action::Mouse { buttons: mouse_button::RIGHT, x: -5, y: 10, wheel: -1 };
        let enc = a.encode().unwrap();
        assert_eq!(enc, vec![0x08, 0x02, 0, 0, 0x02, 0xFB, 0x0A, 0xFF]);
        assert_eq!(Action::decode(&enc), a);
    }

    #[test]
    fn text_spans_multiple_reports() {
        let a = Action::Text { text: "Hello, World!".into() };
        let enc = a.encode().unwrap();
        assert_eq!(enc.len(), 16);
        assert_eq!(enc[0], 2 + 13);
        assert_eq!(enc[1], 0x04);
        assert_eq!(enc[2], 0x8B); // 'H' = h(0x0b) | shift
        assert_eq!(enc[3], 0x08); // 'e'
        assert!(enc[15..].iter().all(|&b| b == 0));
        assert_eq!(Action::decode(&enc), a);
    }

    #[test]
    fn text_limits() {
        let long = "a".repeat(MAX_TEXT_LEN);
        assert_eq!(Action::Text { text: long.clone() }.encode().unwrap().len(), 40);
        assert_eq!(
            Action::Text { text: long + "a" }.encode(),
            Err(EncodeError::TextTooLong(MAX_TEXT_LEN + 1))
        );
        assert_eq!(
            Action::Text { text: "日本".into() }.encode(),
            Err(EncodeError::UnsupportedChar('日'))
        );
        assert_eq!(Action::Text { text: String::new() }.encode(), Err(EncodeError::EmptyText));
    }

    #[test]
    fn unknown_types_are_preserved() {
        let media = [0x08, 0x07, 0x12, 0, 0, 0, 0, 0];
        let a = Action::decode(&media);
        assert_eq!(a, Action::Raw { bytes: media.to_vec() });
        assert_eq!(a.encode().unwrap(), media.to_vec());
        // キー型でも余分なバイトがあるものは保持する
        let odd = [0x08, 0x01, 0x00, 0x04, 0x05, 0, 0, 0];
        assert!(matches!(Action::decode(&odd), Action::Raw { .. }));
    }

    #[test]
    fn trigger_block_preserves_unused_entries() {
        let raw = [0x10, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
        let tb = TriggerBlock::parse(&raw).unwrap();
        assert_eq!(tb.get(0), Trigger::Press);
        let new = tb.with(&[Trigger::Press, Trigger::Release, Trigger::Press]);
        assert_eq!(new.0[2], 0);
        assert_eq!(new.0.len(), 16);
        assert_eq!(new.0[4..], raw[4..]);
        assert_eq!(new.get(1), Trigger::Release);
        assert_eq!(new.padded().len(), 16);
        let short = TriggerBlock::parse(&[0x04, 1, 0, 1, 0, 0, 0, 0]).unwrap();
        assert_eq!(short.0.len(), 4);
        assert_eq!(short.padded().len(), 8);
        assert!(TriggerBlock::parse(&[0x02, 1]).is_none());
    }

    #[test]
    fn firmware_versions() {
        assert_eq!(firmware_version("400-MA179_V5.3"), Some((5, 3)));
        assert_eq!(firmware_version("FS2020U1IR_V5.7"), Some((5, 7)));
        assert!(supports_triggers("400-MA179_V5.3"));
        assert!(!supports_triggers("FS_V3.4"));
        assert!(!supports_triggers("unknown"));
    }

    #[test]
    fn profile_json_roundtrip() {
        let mut p = Profile::factory_default();
        p.pedals[1].action = Action::Text { text: "abc".into() };
        p.pedals[2].trigger = Trigger::Release;
        let back = Profile::from_json(&p.to_json()).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn hex_parsing() {
        assert_eq!(parse_hex("08 07 0x12, ff").unwrap(), vec![8, 7, 0x12, 0xff]);
        assert!(parse_hex("zz").is_err());
    }
}
