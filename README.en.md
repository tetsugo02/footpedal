# footpedal

English | [日本語](README.md)

A tool for configuring the SANWA 400-MA179 foot pedal (a PCsensor FootSwitch inside, USB `3553:b001`).
It runs on macOS and Linux. Settings are written to the pedal's own memory, so once written they work
without this tool and on any computer you plug the pedal into.

The user interface is in Japanese.

## Features

- Assign each of the three pedals to
  - a key (optionally with modifiers; "hold while pressed" or "tap once")
  - a text string (ASCII letters, digits and symbols, up to 38 characters)
  - the mouse (click, move, wheel)
  - nothing
  - raw (edit the hex payload directly, for experimenting with unsupported formats)
- Fire on press or on release (firmware newer than V3.4)
- Review the changes before writing, and read them back afterwards to verify
- Save and load settings as JSON profiles
- Input test: shows the keys the pedal sends and lights up the pedal whose assignment matches

## Install

Run this in a terminal. It installs to `~/.local/bin/footpedal`.

```sh
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | sh
```

| Supported | |
| --- | --- |
| macOS 11 or later | Apple Silicon / Intel |
| Linux (glibc 2.35 or later: Ubuntu 22.04, Debian 12, Fedora 36, …) | x86_64 / aarch64 |

If `~/.local/bin` is not in your `PATH`, the installer prints a line to add to your shell profile (`~/.zshrc`, …).

### One-time setup

**macOS**: the pedal shows up as a keyboard, so the first read or write asks for
"System Settings > Privacy & Security > Input Monitoring". Allow your terminal app
(Terminal.app, iTerm2, …) and reopen it.

**Linux**: to use it without sudo, install the udev rule. The installer prints these commands:

```sh
sudo cp ~/.local/share/footpedal/70-footpedal.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Then unplug and replug the pedal.

### Update

Run the install command again. It replaces the binary if a newer version exists and does nothing if you are up to date.

```sh
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | sh
footpedal --version   # show the installed version
```

### Choosing a version or location

```sh
# install a specific version (also works for downgrading)
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | FOOTPEDAL_VERSION=v0.1.0 sh

# install somewhere else
curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | FOOTPEDAL_INSTALL_DIR=/usr/local/bin sh
```

Set `FOOTPEDAL_FORCE=1` to reinstall the same version.

### Uninstall

```sh
rm ~/.local/bin/footpedal
rm -rf ~/.local/share/footpedal                    # Linux only
sudo rm /etc/udev/rules.d/70-footpedal.rules       # if you installed the udev rule
```

## Usage

```sh
footpedal                 # open the GUI
footpedal --read          # show the pedal's settings
footpedal --dump          # print the pedal's settings as a JSON profile
footpedal --write FILE    # write a JSON profile to the pedal (verified by reading back)
footpedal --version       # show the version
```

`footpedal --dump > my.json`, edit it, then `footpedal --write my.json`.

Japanese fonts are not bundled; the app uses the system's (Hiragino on macOS, a CJK font found
via fontconfig on Linux). If text does not render on Linux, install `fonts-noto-cjk` or similar.

## Profile JSON

```json
{
  "pedals": [
    { "action": { "type": "key", "modifiers": 8, "key": 6, "mode": "Tap" }, "trigger": "Press" },
    { "action": { "type": "text", "text": "Hello!" }, "trigger": "Press" },
    { "action": { "type": "mouse", "buttons": 2, "x": 0, "y": 0, "wheel": 0 }, "trigger": "Release" }
  ]
}
```

- `key` is a USB HID keyboard-page usage code (`4` = A, `5` = B, …); `0` means modifiers only.
- `modifiers` are HID modifier bits: `1` Ctrl, `2` Shift, `4` Alt/Option, `8` Cmd/Super (right-hand keys are `0x10`–`0x80`).
- `mode` is `Hold` (held while the pedal is down) or `Tap` (pressed once).
- `buttons`: `1` left, `2` right, `4` middle. `x` / `y` / `wheel` range from -128 to 127.
- `trigger` is `Press` or `Release`; defaults to `Press` when omitted.
- `{ "type": "raw", "bytes": [...] }` keeps formats the app cannot interpret, byte for byte (the first byte is the length).

Text is sent as US-layout key codes, so some symbols come out differently on a JIS-layout OS.

## Build from source

```sh
cargo install --git https://github.com/tetsugo02/footpedal --locked
```

Requires Rust 1.85 or later. On Debian / Ubuntu, install `pkg-config libudev-dev libxkbcommon-dev` first.

## Development

```sh
cargo run                                                            # GUI
cargo test                                                           # unit + GUI tests (no pedal needed)
FOOTPEDAL_SNAPSHOT_DIR=/tmp/snap cargo test snapshots -- --ignored   # render the main screens to PNG (needs a GPU)
```

| File | Contents |
| --- | --- |
| `src/protocol.rs` | Encoding and decoding of the configuration protocol (no I/O) |
| `src/device.rs` | Talking to the pedal via hidapi |
| `src/worker.rs` | Worker thread that keeps USB I/O off the GUI thread |
| `src/keys.rs` | HID key code table and conversion from egui key events |
| `src/app.rs` | The GUI |
| `src/ui_kit.rs` | Visual building blocks: palette, keycaps, … |
| `src/fonts.rs` | Finding and registering Japanese fonts |
| `install.sh` | The curl installer (also attached to each release) |

### Releasing

1. Bump `version` in `Cargo.toml` and commit (`cargo build` updates `Cargo.lock`).
2. Tag the same version and push:

   ```sh
   git tag v0.2.0
   git push origin main v0.2.0
   ```

3. The Release workflow builds for macOS (aarch64 / x86_64) and Linux (x86_64 / aarch64) and publishes
   a release with the archives, checksums and `install.sh`. It fails if the tag does not match `Cargo.toml`.

The CI workflow runs the tests on every push to `main` and on pull requests.

## License

[MIT](LICENSE)

The protocol is based on notes from [rgerganov/footswitch](https://github.com/rgerganov/footswitch) and
thekdence/treadle-footswitch, and verified on real hardware (400-MA179_V5.3).
This project is not affiliated with SANWA SUPPLY or PCsensor.
