# footpedal

[English](README.en.md) | 日本語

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

## インストール

ターミナルで次を実行します。`~/.local/bin/footpedal` に入ります。

```sh
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | sh
```

| 対応環境 | |
| --- | --- |
| macOS 11 以降 | Apple Silicon / Intel |
| Linux (glibc 2.35 以降。Ubuntu 22.04、Debian 12、Fedora 36 など) | x86_64 / aarch64 |

`~/.local/bin` が PATH に無いと案内が出るので、表示された 1 行をシェルの設定 (`~/.zshrc` など) に足してください。

### 初回だけ必要な設定

**macOS**: ペダルはキーボードとして認識されるため、初回の読み書きで
「システム設定 > プライバシーとセキュリティ > 入力監視」の許可を求められます。
使っているターミナル (Terminal.app, iTerm2 など) を許可し、ターミナルを開き直してください。

**Linux**: sudo なしで使うには udev ルールを入れます。インストーラーが表示するコマンドを実行してください。

```sh
sudo cp ~/.local/share/footpedal/70-footpedal.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

入れたあとペダルを挿し直してください。

### アップデート

インストールと同じコマンドをもう一度実行します。新しいバージョンがあれば入れ替え、最新なら何もしません。

```sh
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | sh
footpedal --version   # 入っているバージョンを確認
```

### バージョンやインストール先を指定する

```sh
# 特定のバージョンを入れる (戻したいときも)
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | FOOTPEDAL_VERSION=v0.1.0 sh

# インストール先を変える
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | FOOTPEDAL_INSTALL_DIR=/usr/local/bin sh
```

`FOOTPEDAL_FORCE=1` を付けると、同じバージョンでも入れ直します。

### アンインストール

```sh
rm ~/.local/bin/footpedal
rm -rf ~/.local/share/footpedal                    # Linux のみ
sudo rm /etc/udev/rules.d/70-footpedal.rules       # Linux で udev ルールを入れた場合
```

## 使い方

```sh
footpedal                 # GUI を開く
footpedal --read          # 本体の設定を表示
footpedal --dump          # 本体の設定をプロファイル JSON で出力
footpedal --write FILE    # プロファイル JSON を本体に書き込む (読み戻して確認)
footpedal --version       # バージョンを表示
```

`footpedal --dump > my.json` で取り出し、編集して `footpedal --write my.json` で戻せます。

日本語フォントは同梱せず、システムのもの (macOS はヒラギノ、Linux は fontconfig で探した CJK フォント) を使います。
Linux で文字が出ない場合は `fonts-noto-cjk` などを入れてください。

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

## ソースからビルド

```sh
cargo install --git https://github.com/tetsugo02/footpedal --locked
```

Rust 1.85 以降が必要です。Linux では先に `pkg-config libudev-dev libxkbcommon-dev` などを入れてください
(Debian / Ubuntu の場合)。

## 開発

```sh
cargo run                                                            # GUI
cargo test                                                           # 単体テスト + GUI テスト (実機不要)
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
| `install.sh` | curl 用のインストーラー (リリースにも添付) |

### リリースの手順

1. `Cargo.toml` の `version` を上げてコミットする (`cargo build` で `Cargo.lock` も更新される)
2. 同じ番号のタグを付けて push する

   ```sh
   git tag v0.2.0
   git push origin main v0.2.0
   ```

3. GitHub Actions の Release ワークフローが macOS (aarch64 / x86_64) と Linux (x86_64 / aarch64) 向けにビルドし、
   アーカイブ・チェックサム・`install.sh` を添付したリリースを作ります。タグと `Cargo.toml` の版が違うと失敗します。

`main` への push とプルリクエストでは CI ワークフローがテストを実行します。

## ライセンス

[MIT](LICENSE)

プロトコルは [rgerganov/footswitch](https://github.com/rgerganov/footswitch) と
thekdence/treadle-footswitch の資料を参考にし、実機 (400-MA179_V5.3) で確かめています。
このプロジェクトは SANWA SUPPLY および PCsensor とは関係ありません。
