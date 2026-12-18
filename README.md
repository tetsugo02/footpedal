# footpedal

SANWA 400-MA179 フットペダル (中身は PCsensor FootSwitch, USB `3553:b001`) の割り当てを設定するツールです。
macOS と Linux で動きます。設定はペダル本体のメモリに書き込まれるので、書き込んだあとはこのツールが無くても、
別のパソコンに挿しても同じ割り当てで動きます。

## できること

- 3 つのペダルそれぞれに割り当てる
  - キー (修飾キーとの組み合わせ可、「押し続ける」/「1 回だけ」)
  - 文字列 (半角英数字と記号、38 文字まで)
  - マウス (クリック・移動・ホイール)
  - なし
  - 詳細 (16 進数のペイロードを直接編集。未対応の形式を試す用)
- 踏んだ時 / 離した時のどちらで反応するか (ファームウェア V3.4 より新しいもの)
- 書き込み前に変更点を確認し、書き込み後に読み戻して一致を確かめる
- 設定を JSON (プロファイル) で保存・読み込み
- 入力テスト: ペダルを踏むと届いたキーを表示し、割り当てと一致したペダルが光る

## ビルドと起動

```sh
cargo run --release            # GUI
```

Rust 2024 edition (rustc 1.85 以降) が必要です。
日本語フォントは同梱せず、システムのもの (macOS はヒラギノ、Linux は fontconfig で探した CJK フォント) を使います。

### コマンドライン

```sh
footpedal --read          # 本体の設定を表示
footpedal --dump          # 本体の設定をプロファイル JSON で出力
footpedal --write FILE    # プロファイル JSON を本体に書き込む (読み戻して確認)
```

`--dump > my.json` で取り出し、編集して `--write my.json` で戻せます。

## 権限

### macOS

ペダルはキーボードとして認識されるため、初回は「システム設定 > プライバシーとセキュリティ > 入力監視」で
このアプリ (ターミナルから起動した場合はターミナル) を許可してください。

### Linux

一般ユーザーで使うには udev ルールを入れます。

```sh
sudo cp packaging/linux/70-footpedal.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

入れたあとペダルを挿し直してください。

## プロファイル JSON

```json
{
  "pedals": [
    { "action": { "type": "key", "modifiers": 8, "key": 6, "mode": "Tap" }, "trigger": "Press" },
    { "action": { "type": "text", "text": "Hello!" }, "trigger": "Press" },
    { "action": { "type": "mouse", "buttons": 2, "x": 0, "y": 0, "wheel": 0 }, "trigger": "Release" }
  ]
}
```

- `key` は USB HID キーボードページのキーコード (`4` = A, `5` = B, …)。`0` なら修飾キーのみ。
- `modifiers` は HID の修飾ビット: `1` Ctrl, `2` Shift, `4` Alt/Option, `8` Cmd/Super (右側は `0x10`〜`0x80`)。
- `mode` は `Hold` (踏んでいる間押し続ける) か `Tap` (1 回だけ)。
- `buttons` は `1` 左, `2` 右, `4` 中。`x` / `y` / `wheel` は -128〜127。
- `trigger` は `Press` (踏んだ時) か `Release` (離した時)。省略すると `Press`。
- `{ "type": "raw", "bytes": [...] }` は解釈できなかった形式をそのまま保持します (先頭は長さバイト)。

文字列は US 配列のキーコードとして送られるため、JIS 配列の OS では一部の記号が別の文字になります。

## 開発

```sh
cargo test                                                     # 単体テスト + GUI テスト (実機不要)
FOOTPEDAL_SNAPSHOT_DIR=/tmp/snap cargo test snapshots -- --ignored   # 主な画面を PNG に描き出す (GPU が必要)
```

| ファイル | 内容 |
| --- | --- |
| `src/protocol.rs` | 設定プロトコルの符号化・復号 (入出力なし) |
| `src/device.rs` | hidapi による実機との送受信 |
| `src/worker.rs` | USB 通信を GUI から切り離すワーカースレッド |
| `src/keys.rs` | HID キーコード表、egui のキー入力からの変換 |
| `src/app.rs` | GUI 本体 |
| `src/ui_kit.rs` | 配色やキーキャップなどの見た目の部品 |
| `src/fonts.rs` | 日本語フォントの検出と登録 |

プロトコルは [rgerganov/footswitch](https://github.com/rgerganov/footswitch) と
thekdence/treadle-footswitch の資料を参考にし、実機 (400-MA179_V5.3) で確かめています。
