//! GUI のテスト (egui_kittest)。実機は使わず、偽の本体状態を流し込む。
//!
//! `FOOTPEDAL_SNAPSHOT_DIR=/path cargo test snapshots -- --ignored` で、
//! 主な画面を PNG に描き出す (GPU が必要なので既定では実行しない)。

use egui::{Modifiers, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use crate::app::App;
use crate::device::DeviceState;
use crate::keys::modifier;
use crate::protocol::{Action, KeyMode, Trigger, TriggerBlock};
use crate::worker::{Command, Event};

fn fake_device() -> DeviceState {
    DeviceState {
        firmware: "400-MA179_V5.3".into(),
        slots: [
            vec![8, 1, 0, 4, 0, 0, 0, 0],
            vec![8, 1, 0, 5, 0, 0, 0, 0],
            vec![8, 1, 0, 6, 0, 0, 0, 0],
        ],
        triggers: TriggerBlock::parse(&[0x10, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),
    }
}

fn harness_with(theme: egui::Theme, connected: bool) -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size(vec2(1080.0, 800.0))
        .with_theme(theme)
        .build_eframe(|cc| App::new(&cc.egui_ctx, false));
    if connected {
        h.state_mut().apply_event(Event::Connected(true));
        h.state_mut().apply_event(Event::ReadDone(Ok(fake_device())));
    }
    h.run();
    h
}

fn harness() -> Harness<'static, App> {
    harness_with(egui::Theme::Light, true)
}

fn is_disabled(h: &Harness<'_, App>, label: &str) -> bool {
    h.get_by_label(label).accesskit_node().is_disabled()
}

#[test]
fn connecting_reads_the_device() {
    let h = harness();
    assert!(matches!(h.state().sent.first(), Some(Command::Read)));
    h.get_by_label("接続中 · 400-MA179_V5.3");
    // 変更が無いので書き込めない
    assert!(is_disabled(&h, "本体に書き込み"));
    assert_eq!(h.state().edit.pedals[0].action, Action::Key { modifiers: 0, key: 0x04, mode: KeyMode::Hold });
}

#[test]
fn capture_key_then_write_with_confirmation() {
    let mut h = harness();
    h.get_all_by_label("キーを押して登録").next().unwrap().click();
    // 取り込み中は枠が明滅し続けるので、決まった回数だけ進める
    h.run_steps(2);
    assert_eq!(h.state().capturing, Some(0));

    h.key_press_modifiers(Modifiers::MAC_CMD, egui::Key::K);
    h.run();
    assert_eq!(h.state().capturing, None);
    assert_eq!(
        h.state().edit.pedals[0].action,
        Action::Key { modifiers: modifier::L_GUI, key: 0x0E, mode: KeyMode::Hold }
    );
    h.get_by_label("変更あり");
    assert!(!is_disabled(&h, "本体に書き込み"));

    h.get_by_label("本体に書き込み").click();
    h.run();
    assert!(h.state().confirm_write);
    h.get_by_label("本体メモリに書き込みますか？");

    h.get_by_label("書き込む").click();
    h.run();
    assert!(!h.state().confirm_write);
    match h.state().sent.last() {
        Some(Command::Write { profile, .. }) => {
            assert_eq!(profile.pedals[0].action, h.state().edit.pedals[0].action);
        }
        _ => panic!("書き込みコマンドが送られていない"),
    }
}

#[test]
fn cancel_confirmation_sends_nothing() {
    let mut h = harness();
    h.state_mut().edit.pedals[2].action = Action::None;
    h.run();
    h.get_by_label("本体に書き込み").click();
    h.run();
    h.get_by_label("キャンセル").click();
    h.run();
    assert!(!h.state().confirm_write);
    assert!(!h.state().sent.iter().any(|c| matches!(c, Command::Write { .. })));
}

#[test]
fn modifier_keycaps_toggle_bits() {
    let mut h = harness();
    let shift = if cfg!(target_os = "macos") { "⇧ shift" } else { "Shift" };
    h.get_all_by_label(shift).nth(1).unwrap().click();
    h.run();
    assert_eq!(
        h.state().edit.pedals[1].action,
        Action::Key { modifiers: modifier::L_SHIFT, key: 0x05, mode: KeyMode::Hold }
    );
    h.get_all_by_label("1 回だけ").nth(1).unwrap().click();
    h.run();
    assert!(matches!(h.state().edit.pedals[1].action, Action::Key { mode: KeyMode::Tap, .. }));
}

#[test]
fn switching_kind_and_trigger() {
    let mut h = harness();
    h.get_all_by_label("文字列").nth(1).unwrap().click();
    h.run();
    assert_eq!(h.state().edit.pedals[1].action, Action::Text { text: String::new() });
    // 空の文字列は書き込めない
    h.get_by_label("文字列が空です");
    assert!(is_disabled(&h, "本体に書き込み"));

    h.get_all_by_label("マウス").nth(2).unwrap().click();
    h.run();
    assert!(matches!(h.state().edit.pedals[2].action, Action::Mouse { buttons: 1, .. }));

    h.get_all_by_label("離した時").nth(2).unwrap().click();
    h.run();
    assert_eq!(h.state().edit.pedals[2].trigger, Trigger::Release);
}

#[test]
fn pressing_an_assigned_key_lights_the_pedal() {
    let mut h = harness();
    h.key_press(egui::Key::B);
    h.run_steps(2);
    assert_eq!(h.state().key_log.front().map(String::as_str), Some("B"));
    assert!(h.state().flash[1].is_finite());
    assert!(!h.state().flash[0].is_finite());
}

#[test]
fn disconnect_blocks_writing() {
    let mut h = harness();
    h.state_mut().edit.pedals[0].action = Action::None;
    h.state_mut().apply_event(Event::Connected(false));
    h.run();
    h.get_by_label("未接続");
    h.get_by_label("ペダルが接続されていません");
    assert!(is_disabled(&h, "本体に書き込み"));
}

#[test]
fn edits_made_while_unplugged_survive_reconnect() {
    let mut h = harness();
    h.state_mut().apply_event(Event::Connected(false));
    h.state_mut().edit.pedals[0].action = Action::Text { text: "hi".into() };
    h.run();
    h.state_mut().apply_event(Event::Connected(true));
    h.state_mut().apply_event(Event::ReadDone(Ok(fake_device())));
    h.run();
    assert_eq!(h.state().edit.pedals[0].action, Action::Text { text: "hi".into() });
    assert!(!is_disabled(&h, "本体に書き込み"));

    // 編集していなければ、再接続で本体の内容に揃う
    let mut h = harness();
    h.state_mut().apply_event(Event::Connected(false));
    let mut dev = fake_device();
    dev.slots[0] = vec![8, 1, 0, 0x1D, 0, 0, 0, 0];
    h.state_mut().apply_event(Event::Connected(true));
    h.state_mut().apply_event(Event::ReadDone(Ok(dev)));
    h.run();
    assert_eq!(h.state().edit.pedals[0].action, Action::Key { modifiers: 0, key: 0x1D, mode: KeyMode::Hold });
}

#[test]
fn closing_with_unwritten_edits_asks_first() {
    let mut h = harness();
    // 変更が無ければそのまま閉じる
    assert!(!h.state_mut().on_close_requested());

    h.state_mut().edit.pedals[1].action = Action::None;
    assert!(h.state_mut().on_close_requested());
    h.run();
    h.get_by_label("本体に書き込んでいない変更があります");
    h.get_by_label("キャンセル").click();
    h.run();
    assert!(!h.state().confirm_close && !h.state().allow_close);

    assert!(h.state_mut().on_close_requested());
    h.run();
    h.get_by_label("閉じる").click();
    h.run();
    assert!(h.state().allow_close);
    assert!(!h.state_mut().on_close_requested());
}

#[test]
fn closing_is_blocked_while_writing() {
    let mut h = harness();
    h.state_mut().edit.pedals[0].action = Action::None;
    h.state_mut().allow_close = true;
    h.state_mut().confirm_write = true;
    h.run();
    h.get_by_label("書き込む").click();
    h.run();
    assert!(h.state().writing);
    assert!(h.state_mut().on_close_requested());
    h.state_mut().apply_event(Event::WriteDone(Ok(DeviceState {
        slots: [vec![8, 1, 0, 0, 0, 0, 0, 0], vec![8, 1, 0, 5, 0, 0, 0, 0], vec![8, 1, 0, 6, 0, 0, 0, 0]],
        ..fake_device()
    })));
    assert!(!h.state().writing);
    assert!(!h.state_mut().on_close_requested());
}

/// 主な画面を PNG に描き出す (デザイン確認用)。
#[test]
#[ignore]
fn snapshots() {
    let Some(dir) = std::env::var_os("FOOTPEDAL_SNAPSHOT_DIR") else { return };
    let dir = std::path::PathBuf::from(dir);
    let save = |h: &mut Harness<'_, App>, name: &str| {
        let img = h.render().expect("描画に失敗");
        img.save(dir.join(format!("{name}.png"))).unwrap();
    };

    let mut h = harness();
    save(&mut h, "01-connected");

    h.state_mut().edit.pedals[0].action =
        Action::Key { modifiers: modifier::L_GUI | modifier::L_SHIFT, key: 0x06, mode: KeyMode::Tap };
    h.state_mut().edit.pedals[1].action = Action::Text { text: "Hello!".into() };
    h.state_mut().edit.pedals[2].action = Action::Mouse { buttons: 2, x: 0, y: 0, wheel: 0 };
    h.state_mut().edit.pedals[2].trigger = Trigger::Release;
    h.run();
    h.key_press(egui::Key::B);
    h.get_all_by_label("キーを押して登録").next().unwrap().click();
    h.run_steps(2);
    save(&mut h, "02-editing");

    h.state_mut().capturing = None;
    h.state_mut().confirm_write = true;
    h.run();
    save(&mut h, "03-confirm");

    let mut h = harness_with(egui::Theme::Light, false);
    save(&mut h, "04-disconnected");

    let mut h = harness_with(egui::Theme::Dark, true);
    h.state_mut().edit.pedals[0].action =
        Action::Key { modifiers: modifier::L_GUI, key: 0x06, mode: KeyMode::Hold };
    h.run();
    save(&mut h, "05-dark");

    let mut h = harness();
    h.state_mut().edit.pedals[1].action = Action::None;
    h.state_mut().on_close_requested();
    h.run();
    save(&mut h, "06-close");

    // 最小サイズでも文字が区画からはみ出さないこと
    let mut h = harness();
    h.set_size(vec2(820.0, 620.0));
    h.state_mut().edit.pedals[0].action =
        Action::Key { modifiers: modifier::L_CTRL | modifier::L_ALT, key: 0x2A, mode: KeyMode::Tap };
    h.run();
    save(&mut h, "07-narrow");
}
