#!/bin/sh
# footpedal のインストール / アップデート (macOS, Linux)
# Install or update footpedal (macOS, Linux).
#
#   curl -fsSL https://github.com/tetsugo02/footpedal/releases/latest/download/install.sh | sh
#
# 環境変数 / Environment variables:
#   FOOTPEDAL_VERSION      入れるバージョン (例: v0.2.0)。既定は最新 / version to install (default: latest)
#   FOOTPEDAL_INSTALL_DIR  インストール先 (既定: ~/.local/bin) / install directory
#   FOOTPEDAL_FORCE=1      同じバージョンでも入れ直す / reinstall even if up to date

set -eu

REPO="tetsugo02/footpedal"
BIN="footpedal"
INSTALL_DIR="${FOOTPEDAL_INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${FOOTPEDAL_VERSION:-latest}"
FORCE="${FOOTPEDAL_FORCE:-0}"

say() { printf '%s\n' "$*"; }
err() {
    printf 'footpedal-install: error: %s\n' "$*" >&2
    exit 1
}
need() { command -v "$1" >/dev/null 2>&1 || err "'$1' が必要です / '$1' is required"; }

need curl
need tar
need uname
need mktemp

# ── 対象の判定 / detect platform ──────────────────────────────
os=$(uname -s)
arch=$(uname -m)
case "$os" in
    Darwin) os="apple-darwin" ;;
    Linux) os="unknown-linux-gnu" ;;
    *) err "未対応の OS です / unsupported OS: $os" ;;
esac
case "$arch" in
    x86_64 | amd64) arch="x86_64" ;;
    arm64 | aarch64) arch="aarch64" ;;
    *) err "未対応の CPU です / unsupported CPU: $arch" ;;
esac
# Rosetta 2 上のシェルからでも Apple Silicon 版を入れる
if [ "$os" = "apple-darwin" ] && [ "$arch" = "x86_64" ] &&
    [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = "1" ]; then
    arch="aarch64"
fi
target="$arch-$os"

# ── バージョンの決定 / resolve version ────────────────────────
if [ "$VERSION" = "latest" ]; then
    # /releases/latest は /releases/tag/vX.Y.Z へ転送される
    url=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") ||
        err "最新リリースを取得できません / cannot reach GitHub"
    tag=${url##*/}
else
    case "$VERSION" in
        v*) tag="$VERSION" ;;
        *) tag="v$VERSION" ;;
    esac
fi
case "$tag" in
    v[0-9]*) ;;
    *) err "リリースが見つかりません / no release found" ;;
esac

current=""
if [ -x "$INSTALL_DIR/$BIN" ]; then
    current=$("$INSTALL_DIR/$BIN" --version 2>/dev/null | awk '{print $2}') || current=""
fi
if [ "v$current" = "$tag" ] && [ "$FORCE" != "1" ]; then
    say "footpedal $tag は最新です / is already up to date ($INSTALL_DIR/$BIN)"
    exit 0
fi

# ── ダウンロードと検証 / download and verify ──────────────────
name="$BIN-$tag-$target"
base="https://github.com/$REPO/releases/download/$tag"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

say "ダウンロード中 / downloading $name.tar.gz"
curl -fsSL --proto '=https' --tlsv1.2 -o "$tmp/$name.tar.gz" "$base/$name.tar.gz" ||
    err "$tag に $target 向けのファイルがありません / no build for $target in $tag"
curl -fsSL --proto '=https' --tlsv1.2 -o "$tmp/$name.tar.gz.sha256" "$base/$name.tar.gz.sha256" ||
    err "チェックサムを取得できません / cannot download checksum"

expected=$(awk '{print $1}' "$tmp/$name.tar.gz.sha256")
if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "$tmp/$name.tar.gz" | awk '{print $1}')
elif command -v shasum >/dev/null 2>&1; then
    actual=$(shasum -a 256 "$tmp/$name.tar.gz" | awk '{print $1}')
else
    err "sha256sum か shasum が必要です / sha256sum or shasum is required"
fi
[ "$expected" = "$actual" ] || err "チェックサムが一致しません / checksum mismatch"

tar -xzf "$tmp/$name.tar.gz" -C "$tmp"
[ -f "$tmp/$name/$BIN" ] || err "アーカイブの中身が不正です / unexpected archive layout"

# ── 配置 / install ────────────────────────────────────────────
mkdir -p "$INSTALL_DIR"
# 同じディレクトリに置いてから mv で入れ替える (起動中でも安全)
cp "$tmp/$name/$BIN" "$INSTALL_DIR/.$BIN.new"
chmod 755 "$INSTALL_DIR/.$BIN.new"
mv -f "$INSTALL_DIR/.$BIN.new" "$INSTALL_DIR/$BIN"

if [ -n "$current" ]; then
    say "footpedal を v$current → $tag に更新しました / updated ($INSTALL_DIR/$BIN)"
else
    say "footpedal $tag をインストールしました / installed ($INSTALL_DIR/$BIN)"
fi

# ── 後始末の案内 / follow-up hints ────────────────────────────
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        say ""
        say "$INSTALL_DIR が PATH にありません。シェルの設定に次を追加してください:"
        say "$INSTALL_DIR is not in your PATH. Add this to your shell profile:"
        say "  export PATH=\"$INSTALL_DIR:\$PATH\""
        ;;
esac

if [ "$os" = "unknown-linux-gnu" ]; then
    share="${XDG_DATA_HOME:-$HOME/.local/share}/footpedal"
    mkdir -p "$share"
    cp "$tmp/$name/70-footpedal.rules" "$share/"
    if ! cmp -s "$share/70-footpedal.rules" /etc/udev/rules.d/70-footpedal.rules 2>/dev/null; then
        say ""
        say "sudo なしで使うには udev ルールを入れてください (初回・更新時のみ):"
        say "To use it without sudo, install the udev rule (first time / when it changes):"
        say "  sudo cp \"$share/70-footpedal.rules\" /etc/udev/rules.d/"
        say "  sudo udevadm control --reload-rules && sudo udevadm trigger"
    fi
fi
