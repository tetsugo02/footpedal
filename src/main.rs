//! SANWA 400-MA179 (PCsensor FootSwitch 3553:b001) 設定ツール。
//!
//! 引数なしで GUI を起動する。CLI:
//!   footpedal --read            本体の設定を表示
//!   footpedal --dump            本体の設定をプロファイル JSON で出力
//!   footpedal --write FILE      プロファイル JSON を本体に書き込む (読み戻して確認)
//!   footpedal --version         バージョンを表示

mod app;
#[cfg(test)]
mod app_tests;
mod device;
mod fonts;
mod keys;
mod protocol;
mod ui_kit;
mod worker;

use anyhow::{Context, Result};
use hidapi::HidApi;

const USAGE: &str = "\
使い方:
  footpedal                 GUI を起動
  footpedal --read          本体の設定を表示
  footpedal --dump          本体の設定をプロファイル JSON で出力
  footpedal --write FILE    プロファイル JSON を本体に書き込む (読み戻して確認)
  footpedal --version       バージョンを表示
  footpedal --help          このヘルプ";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        None => app::run().map_err(|e| anyhow::anyhow!("GUI を起動できません: {e}")),
        Some("--read") => cli_read(),
        Some("--dump") => cli_dump(),
        Some("--write") => match args.get(1) {
            Some(path) => cli_write(path),
            None => Err(anyhow::anyhow!("--write にはファイルを指定してください\n\n{USAGE}")),
        },
        Some("--version" | "-V") => {
            println!("footpedal {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--help" | "-h") => {
            println!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(anyhow::anyhow!("不明な引数: {other}\n\n{USAGE}")),
    };
    if let Err(e) = result {
        eprintln!("エラー: {e:#}");
        std::process::exit(1);
    }
}

fn open() -> Result<device::Pedal> {
    let mut api = HidApi::new().context("HID API を初期化できません")?;
    device::Pedal::open(&mut api)
}

fn cli_read() -> Result<()> {
    let pedal = open()?;
    let st = pedal.read_all()?;
    println!("ファームウェア: {}", st.firmware);
    let profile = st.profile();
    for (i, p) in profile.pedals.iter().enumerate() {
        let trig = match (&st.triggers, p.trigger) {
            (None, _) => "",
            (Some(_), protocol::Trigger::Press) => "  [踏んだ時]",
            (Some(_), protocol::Trigger::Release) => "  [離した時]",
        };
        println!(
            "{}: {}{}\n    raw: {}",
            protocol::PEDAL_NAMES[i],
            p.action.summary(),
            trig,
            protocol::hex(&st.slots[i])
        );
    }
    if let Some(t) = &st.triggers {
        println!("トリガー raw: {}", protocol::hex(&t.0));
    }
    Ok(())
}

fn cli_dump() -> Result<()> {
    let st = open()?.read_all()?;
    println!("{}", st.profile().to_json());
    Ok(())
}

fn cli_write(path: &str) -> Result<()> {
    let json = std::fs::read_to_string(path).with_context(|| format!("{path} を読めません"))?;
    let profile = protocol::Profile::from_json(&json).context("プロファイル JSON の形式が不正です")?;
    let pedal = open()?;
    let current = pedal.read_all()?;
    if current.profile() == profile {
        println!("本体の設定は既に同じです。書き込みは行いません。");
        return Ok(());
    }
    // write_profile がバイト単位で読み戻し確認まで行う
    pedal.write_profile(&profile, &current, &mut |line| println!("{line}"))?;
    Ok(())
}
