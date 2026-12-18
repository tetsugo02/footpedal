//! 日本語フォントをシステムから探して egui に登録する (フォントは同梱しない)。

use std::path::PathBuf;
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// (パス, .ttc 内のフェイス番号)
fn candidates() -> Vec<(PathBuf, u32)> {
    let mut v: Vec<(PathBuf, u32)> = vec![];
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if cfg!(target_os = "macos") {
        for p in [
            "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
            "/System/Library/Fonts/Hiragino Sans W3.ttc",
            "/System/Library/Fonts/ヒラギノ丸ゴ ProN W4.ttc",
            "/Library/Fonts/Arial Unicode.ttf",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        ] {
            v.push((p.into(), 0));
        }
    } else {
        // Linux: fontconfig に日本語フォントを尋ねる
        if let Ok(out) = std::process::Command::new("fc-match")
            .args(["-f", "%{file}\n%{index}", ":lang=ja"])
            .output()
        {
            let s = String::from_utf8_lossy(&out.stdout);
            let mut lines = s.lines();
            if let Some(file) = lines.next().filter(|f| !f.is_empty()) {
                let idx = lines.next().and_then(|i| i.trim().parse().ok()).unwrap_or(0);
                v.push((file.into(), idx));
            }
        }
        for p in [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/fonts-japanese-gothic.ttf",
            "/usr/share/fonts/opentype/ipaexfont-gothic/ipaexg.ttf",
            "/usr/share/fonts/truetype/takao-gothic/TakaoPGothic.ttf",
            "/usr/share/fonts/truetype/vlgothic/VL-PGothic-Regular.ttf",
        ] {
            v.push((p.into(), 0));
        }
    }
    if let Some(h) = home {
        for p in ["Library/Fonts/NotoSansCJKjp-Regular.otf", ".local/share/fonts/NotoSansCJKjp-Regular.otf"] {
            v.push((h.join(p), 0));
        }
    }
    v
}

/// 見出し用の太字フォントファミリー名。
pub const BOLD: &str = "bold";

fn bold_candidates() -> Vec<(PathBuf, u32)> {
    let mut v: Vec<(PathBuf, u32)> = vec![];
    if cfg!(target_os = "macos") {
        v.push(("/System/Library/Fonts/ヒラギノ角ゴシック W6.ttc".into(), 0));
    } else {
        if let Ok(out) = std::process::Command::new("fc-match")
            .args(["-f", "%{file}\n%{index}", ":lang=ja:weight=bold"])
            .output()
        {
            let s = String::from_utf8_lossy(&out.stdout);
            let mut lines = s.lines();
            if let Some(file) = lines.next().filter(|f| !f.is_empty()) {
                let idx = lines.next().and_then(|i| i.trim().parse().ok()).unwrap_or(0);
                v.push((file.into(), idx));
            }
        }
        for p in [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Bold.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Bold.ttc",
        ] {
            v.push((p.into(), 0));
        }
    }
    v
}

/// 日本語フォントを登録する。見つからなければ false。
/// 太字ファミリー (`BOLD`) は常に登録する (太字が無ければ通常の字形で代用)。
pub fn install(ctx: &egui::Context) -> bool {
    let ok = install_inner(ctx);
    if !ok {
        let mut fonts = FontDefinitions::default();
        let prop = fonts.families[&FontFamily::Proportional].clone();
        fonts.families.insert(FontFamily::Name(BOLD.into()), prop);
        ctx.set_fonts(fonts);
    }
    ok
}

fn install_inner(ctx: &egui::Context) -> bool {
    let Some((path, index, bytes)) = candidates()
        .into_iter()
        .find_map(|(p, i)| std::fs::read(&p).ok().map(|b| (p, i, b)))
    else {
        return false;
    };
    let mut fonts = FontDefinitions::default();
    let mut data = FontData::from_owned(bytes);
    data.index = index;
    fonts.font_data.insert("jp".into(), Arc::new(data));
    // ⌃ ⌥ ⇧ などの記号 (ヒラギノには無い)
    let symbols = ["/System/Library/Fonts/Apple Symbols.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
        .iter()
        .find_map(|p| std::fs::read(p).ok());
    if let Some(b) = symbols {
        fonts.font_data.insert("symbols".into(), Arc::new(FontData::from_owned(b)));
    }
    // 本文は日本語フォントを主にして和欧の高さを揃え、既定フォント (絵文字など) で補う
    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, "jp".into());
    if fonts.font_data.contains_key("symbols") {
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(1, "symbols".into());
    }
    // 等幅は既定フォント (16 進表示用) を主にし、日本語を補う
    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.push("jp".into());
    // 太字: 見つかればそれを先頭に、あとは本文と同じ並び
    let mut bold = fonts.families[&FontFamily::Proportional].clone();
    if let Some((_, idx, b)) = bold_candidates()
        .into_iter()
        .find_map(|(p, i)| std::fs::read(&p).ok().map(|b| (p, i, b)))
    {
        let mut d = FontData::from_owned(b);
        d.index = idx;
        fonts.font_data.insert("jp-bold".into(), Arc::new(d));
        bold.insert(0, "jp-bold".into());
    }
    fonts.families.insert(FontFamily::Name(BOLD.into()), bold);
    ctx.set_fonts(fonts);
    eprintln!("日本語フォント: {}", path.display());
    true
}
