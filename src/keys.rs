//! USB HID キーボードページ (0x07) のキーコード表と、egui のキー入力からの変換。

/// 1 つのキー: HID キーコードと表示名。
#[derive(Debug, Clone, Copy)]
pub struct KeyDef {
    pub code: u8,
    pub name: &'static str,
    /// 文字列モードで使う ASCII 文字 (Shift なし)。
    pub ch: Option<char>,
    /// 文字列モードで使う ASCII 文字 (Shift あり、US 配列)。
    pub shifted: Option<char>,
}

const fn k(code: u8, name: &'static str) -> KeyDef {
    KeyDef { code, name, ch: None, shifted: None }
}

const fn c(code: u8, name: &'static str, ch: char, shifted: char) -> KeyDef {
    KeyDef { code, name, ch: Some(ch), shifted: Some(shifted) }
}

/// 選択肢として出すキーの一覧 (表示順)。
pub const KEYS: &[KeyDef] = &[
    c(0x04, "A", 'a', 'A'),
    c(0x05, "B", 'b', 'B'),
    c(0x06, "C", 'c', 'C'),
    c(0x07, "D", 'd', 'D'),
    c(0x08, "E", 'e', 'E'),
    c(0x09, "F", 'f', 'F'),
    c(0x0A, "G", 'g', 'G'),
    c(0x0B, "H", 'h', 'H'),
    c(0x0C, "I", 'i', 'I'),
    c(0x0D, "J", 'j', 'J'),
    c(0x0E, "K", 'k', 'K'),
    c(0x0F, "L", 'l', 'L'),
    c(0x10, "M", 'm', 'M'),
    c(0x11, "N", 'n', 'N'),
    c(0x12, "O", 'o', 'O'),
    c(0x13, "P", 'p', 'P'),
    c(0x14, "Q", 'q', 'Q'),
    c(0x15, "R", 'r', 'R'),
    c(0x16, "S", 's', 'S'),
    c(0x17, "T", 't', 'T'),
    c(0x18, "U", 'u', 'U'),
    c(0x19, "V", 'v', 'V'),
    c(0x1A, "W", 'w', 'W'),
    c(0x1B, "X", 'x', 'X'),
    c(0x1C, "Y", 'y', 'Y'),
    c(0x1D, "Z", 'z', 'Z'),
    c(0x1E, "1", '1', '!'),
    c(0x1F, "2", '2', '@'),
    c(0x20, "3", '3', '#'),
    c(0x21, "4", '4', '$'),
    c(0x22, "5", '5', '%'),
    c(0x23, "6", '6', '^'),
    c(0x24, "7", '7', '&'),
    c(0x25, "8", '8', '*'),
    c(0x26, "9", '9', '('),
    c(0x27, "0", '0', ')'),
    k(0x28, "Enter"),
    k(0x29, "Esc"),
    k(0x2A, "Backspace"),
    k(0x2B, "Tab"),
    c(0x2C, "Space", ' ', ' '),
    c(0x2D, "-", '-', '_'),
    c(0x2E, "=", '=', '+'),
    c(0x2F, "[", '[', '{'),
    c(0x30, "]", ']', '}'),
    c(0x31, "\\", '\\', '|'),
    c(0x33, ";", ';', ':'),
    c(0x34, "'", '\'', '"'),
    c(0x35, "`", '`', '~'),
    c(0x36, ",", ',', '<'),
    c(0x37, ".", '.', '>'),
    c(0x38, "/", '/', '?'),
    k(0x39, "Caps Lock"),
    k(0x3A, "F1"),
    k(0x3B, "F2"),
    k(0x3C, "F3"),
    k(0x3D, "F4"),
    k(0x3E, "F5"),
    k(0x3F, "F6"),
    k(0x40, "F7"),
    k(0x41, "F8"),
    k(0x42, "F9"),
    k(0x43, "F10"),
    k(0x44, "F11"),
    k(0x45, "F12"),
    k(0x68, "F13"),
    k(0x69, "F14"),
    k(0x6A, "F15"),
    k(0x6B, "F16"),
    k(0x6C, "F17"),
    k(0x6D, "F18"),
    k(0x6E, "F19"),
    k(0x6F, "F20"),
    k(0x70, "F21"),
    k(0x71, "F22"),
    k(0x72, "F23"),
    k(0x73, "F24"),
    k(0x46, "Print Screen"),
    k(0x47, "Scroll Lock"),
    k(0x48, "Pause"),
    k(0x49, "Insert"),
    k(0x4A, "Home"),
    k(0x4B, "Page Up"),
    k(0x4C, "Delete (⌦)"),
    k(0x4D, "End"),
    k(0x4E, "Page Down"),
    k(0x4F, "→"),
    k(0x50, "←"),
    k(0x51, "↓"),
    k(0x52, "↑"),
    k(0x53, "Num Lock / Clear"),
    k(0x54, "テンキー /"),
    k(0x55, "テンキー *"),
    k(0x56, "テンキー -"),
    k(0x57, "テンキー +"),
    k(0x58, "テンキー Enter"),
    k(0x59, "テンキー 1"),
    k(0x5A, "テンキー 2"),
    k(0x5B, "テンキー 3"),
    k(0x5C, "テンキー 4"),
    k(0x5D, "テンキー 5"),
    k(0x5E, "テンキー 6"),
    k(0x5F, "テンキー 7"),
    k(0x60, "テンキー 8"),
    k(0x61, "テンキー 9"),
    k(0x62, "テンキー 0"),
    k(0x63, "テンキー ."),
    k(0x67, "テンキー ="),
    k(0x65, "Menu (Application)"),
    k(0x7F, "Mute"),
    k(0x80, "Volume Up"),
    k(0x81, "Volume Down"),
    // JIS キーボード固有のキー
    k(0x87, "JIS ろ (_)"),
    k(0x88, "JIS カタカナ/ひらがな"),
    k(0x89, "JIS ¥"),
    k(0x8A, "JIS 変換"),
    k(0x8B, "JIS 無変換"),
    k(0x90, "かな (LANG1)"),
    k(0x91, "英数 (LANG2)"),
];

pub fn find(code: u8) -> Option<&'static KeyDef> {
    KEYS.iter().find(|d| d.code == code)
}

/// 表示名。表に無いコードは 16 進数で返す。
pub fn name(code: u8) -> String {
    match find(code) {
        Some(d) => d.name.to_string(),
        None => format!("0x{code:02X}"),
    }
}

/// 文字列モード: 本体は「HID キーコード | 0x80」を Shift 付きとして扱う (US 配列前提)。
pub const TEXT_SHIFT: u8 = 0x80;

/// ASCII 1 文字を文字列モード用のバイトに変換する。
pub fn encode_char(ch: char) -> Option<u8> {
    for d in KEYS {
        if d.ch == Some(ch) {
            return Some(d.code);
        }
    }
    for d in KEYS {
        if d.shifted == Some(ch) && d.code < 0x80 {
            return Some(d.code | TEXT_SHIFT);
        }
    }
    match ch {
        '\n' => Some(0x28),
        '\t' => Some(0x2B),
        _ => None,
    }
}

/// 文字列モードのバイトを ASCII 1 文字に戻す。
pub fn decode_char(b: u8) -> Option<char> {
    let shifted = b & TEXT_SHIFT != 0 && (b & !TEXT_SHIFT) < 0x60;
    let code = if shifted { b & !TEXT_SHIFT } else { b };
    let d = find(code)?;
    match code {
        0x28 if !shifted => return Some('\n'),
        0x2B if !shifted => return Some('\t'),
        _ => {}
    }
    if shifted { d.shifted } else { d.ch }
}

/// egui の物理キーを HID キーコードに変換する。物理位置ベースなので JIS 配列でも正しいコードになる。
pub fn from_egui(key: egui::Key) -> Option<u8> {
    use egui::Key as K;
    let code = match key {
        K::A => 0x04,
        K::B => 0x05,
        K::C => 0x06,
        K::D => 0x07,
        K::E => 0x08,
        K::F => 0x09,
        K::G => 0x0A,
        K::H => 0x0B,
        K::I => 0x0C,
        K::J => 0x0D,
        K::K => 0x0E,
        K::L => 0x0F,
        K::M => 0x10,
        K::N => 0x11,
        K::O => 0x12,
        K::P => 0x13,
        K::Q => 0x14,
        K::R => 0x15,
        K::S => 0x16,
        K::T => 0x17,
        K::U => 0x18,
        K::V => 0x19,
        K::W => 0x1A,
        K::X => 0x1B,
        K::Y => 0x1C,
        K::Z => 0x1D,
        K::Num1 | K::Exclamationmark => 0x1E,
        K::Num2 => 0x1F,
        K::Num3 => 0x20,
        K::Num4 => 0x21,
        K::Num5 => 0x22,
        K::Num6 => 0x23,
        K::Num7 => 0x24,
        K::Num8 => 0x25,
        K::Num9 => 0x26,
        K::Num0 => 0x27,
        K::Enter => 0x28,
        K::Escape => 0x29,
        K::Backspace => 0x2A,
        K::Tab => 0x2B,
        K::Space => 0x2C,
        K::Minus => 0x2D,
        K::Equals | K::Plus => 0x2E,
        K::OpenBracket | K::OpenCurlyBracket => 0x2F,
        K::CloseBracket | K::CloseCurlyBracket => 0x30,
        K::Backslash | K::Pipe => 0x31,
        K::Semicolon | K::Colon => 0x33,
        K::Quote => 0x34,
        K::Backtick => 0x35,
        K::Comma => 0x36,
        K::Period => 0x37,
        K::Slash | K::Questionmark => 0x38,
        K::F1 => 0x3A,
        K::F2 => 0x3B,
        K::F3 => 0x3C,
        K::F4 => 0x3D,
        K::F5 => 0x3E,
        K::F6 => 0x3F,
        K::F7 => 0x40,
        K::F8 => 0x41,
        K::F9 => 0x42,
        K::F10 => 0x43,
        K::F11 => 0x44,
        K::F12 => 0x45,
        K::F13 => 0x68,
        K::F14 => 0x69,
        K::F15 => 0x6A,
        K::F16 => 0x6B,
        K::F17 => 0x6C,
        K::F18 => 0x6D,
        K::F19 => 0x6E,
        K::F20 => 0x6F,
        K::F21 => 0x70,
        K::F22 => 0x71,
        K::F23 => 0x72,
        K::F24 => 0x73,
        K::Insert => 0x49,
        K::Home => 0x4A,
        K::PageUp => 0x4B,
        K::Delete => 0x4C,
        K::End => 0x4D,
        K::PageDown => 0x4E,
        K::ArrowRight => 0x4F,
        K::ArrowLeft => 0x50,
        K::ArrowDown => 0x51,
        K::ArrowUp => 0x52,
        _ => return None,
    };
    Some(code)
}

/// 修飾キーのビット (HID 標準)。
pub mod modifier {
    pub const L_CTRL: u8 = 0x01;
    pub const L_SHIFT: u8 = 0x02;
    pub const L_ALT: u8 = 0x04;
    pub const L_GUI: u8 = 0x08;
    pub const R_CTRL: u8 = 0x10;
    pub const R_SHIFT: u8 = 0x20;
    pub const R_ALT: u8 = 0x40;
    pub const R_GUI: u8 = 0x80;
}

/// 修飾キーの表示名 (キーキャップ用)。macOS の並び (⌃ ⌥ ⇧ ⌘) に合わせる。
pub fn modifier_labels() -> [(u8, &'static str); 8] {
    use modifier::*;
    if cfg!(target_os = "macos") {
        [
            (L_CTRL, "⌃ ctrl"),
            (L_ALT, "⌥ opt"),
            (L_SHIFT, "⇧ shift"),
            (L_GUI, "⌘ cmd"),
            (R_CTRL, "右 ⌃"),
            (R_ALT, "右 ⌥"),
            (R_SHIFT, "右 ⇧"),
            (R_GUI, "右 ⌘"),
        ]
    } else {
        [
            (L_CTRL, "Ctrl"),
            (L_ALT, "Alt"),
            (L_SHIFT, "Shift"),
            (L_GUI, "Super"),
            (R_CTRL, "右 Ctrl"),
            (R_ALT, "右 Alt"),
            (R_SHIFT, "右 Shift"),
            (R_GUI, "右 Super"),
        ]
    }
}

/// 修飾キーをキーキャップ 1 個ずつの表記に分ける (例: ["⌘", "⇧"])。
pub fn modifier_symbols(mods: u8) -> Vec<String> {
    use modifier::*;
    let mac = cfg!(target_os = "macos");
    let items: [(u8, &str, &str); 4] = [
        (L_CTRL | R_CTRL, "⌃", "Ctrl"),
        (L_ALT | R_ALT, "⌥", "Alt"),
        (L_SHIFT | R_SHIFT, "⇧", "Shift"),
        (L_GUI | R_GUI, "⌘", "Super"),
    ];
    items
        .iter()
        .filter(|(mask, _, _)| mods & mask != 0)
        .map(|(_, m, o)| if mac { m.to_string() } else { o.to_string() })
        .collect()
}

/// 右側の修飾キーを左側のビットに寄せる (入力との照合用)。
pub fn normalize_mods(mods: u8) -> u8 {
    (mods & 0x0F) | (mods >> 4)
}

/// キーキャップに載せる短い表記。
pub fn short_name(code: u8) -> String {
    match code {
        0x28 => "⏎".into(),
        0x29 => "esc".into(),
        0x2A => "⌫".into(),
        0x2B => "⇥".into(),
        0x2C => "space".into(),
        0x4C => "⌦".into(),
        0x58 => "⌤".into(),
        _ => name(code),
    }
}

/// 修飾キーの短い表記 (例: "⌘⇧" / "Ctrl+Shift+")。
pub fn modifier_prefix(mods: u8) -> String {
    use modifier::*;
    let mac = cfg!(target_os = "macos");
    let mut s = String::new();
    let items: [(u8, &str, &str); 4] = [
        (L_CTRL | R_CTRL, "⌃", "Ctrl+"),
        (L_ALT | R_ALT, "⌥", "Alt+"),
        (L_SHIFT | R_SHIFT, "⇧", "Shift+"),
        (L_GUI | R_GUI, "⌘", "Super+"),
    ];
    for (mask, m, o) in items {
        if mods & mask != 0 {
            s.push_str(if mac { m } else { o });
        }
    }
    s
}

/// egui の修飾キー状態を HID のビットに変換する。
pub fn mods_from_egui(m: egui::Modifiers) -> u8 {
    use modifier::*;
    let mut b = 0;
    if m.ctrl {
        b |= L_CTRL;
    }
    if m.shift {
        b |= L_SHIFT;
    }
    if m.alt {
        b |= L_ALT;
    }
    if m.mac_cmd {
        b |= L_GUI;
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique() {
        for (i, a) in KEYS.iter().enumerate() {
            for b in &KEYS[i + 1..] {
                assert_ne!(a.code, b.code, "{} と {}", a.name, b.name);
            }
        }
    }

    #[test]
    fn text_roundtrip_matches_footswitch_table() {
        // footswitch (rgerganov) の keymap と同じ値になること
        assert_eq!(encode_char('a'), Some(0x04));
        assert_eq!(encode_char('A'), Some(0x84));
        assert_eq!(encode_char('!'), Some(0x9E));
        assert_eq!(encode_char('?'), Some(0xB8));
        assert_eq!(encode_char('_'), Some(0xAD));
        assert_eq!(encode_char(' '), Some(0x2C));
        for ch in (0x20u8..0x7F).map(char::from) {
            let b = encode_char(ch).unwrap_or_else(|| panic!("{ch:?} を符号化できない"));
            assert_eq!(decode_char(b), Some(ch), "{ch:?}");
        }
        assert_eq!(encode_char('あ'), None);
    }
}
