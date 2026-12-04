#!/bin/sh
# voxclaudewatch-tui installer.
#
#   curl -fsSL https://raw.githubusercontent.com/savagz/vox-claudewatch-tui/main/install.sh | sh
#
# Options:
#   --prefix <dir>   Install directory (default /usr/local/bin)
#   --version <tag>  Version to install, e.g. v1.0.0 (default: latest)
#   --uninstall      Remove the installed binary
#   -h, --help       Show this help
#
# Environment: VOXCLAUDEWATCH_VERSION is equivalent to --version.

set -eu

REPO="savagz/vox-claudewatch-tui"
BIN="voxclaudewatch-tui"
PREFIX="/usr/local/bin"
VERSION="${VOXCLAUDEWATCH_VERSION:-}"
UNINSTALL=0

info() { printf '%s\n' "$*"; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }

usage() {
    cat <<'EOF_USAGE'
voxclaudewatch-tui installer.

  curl -fsSL https://raw.githubusercontent.com/savagz/vox-claudewatch-tui/main/install.sh | sh

Options:
  --prefix <dir>   Install directory (default /usr/local/bin)
  --version <tag>  Version to install, e.g. v1.0.0 (default: latest)
  --uninstall      Remove the installed binary
  -h, --help       Show this help

Environment: VOXCLAUDEWATCH_VERSION is equivalent to --version.
EOF_USAGE
}

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix)
            [ $# -ge 2 ] || die "--prefix requires a directory"
            PREFIX="$2"; shift 2 ;;
        --version)
            [ $# -ge 2 ] || die "--version requires a tag"
            VERSION="$2"; shift 2 ;;
        --uninstall) UNINSTALL=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) die "unknown option: $1" ;;
    esac
done

as_root() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    else
        die "write permission on $PREFIX is required (use --prefix or install sudo)"
    fi
}

install_file() {
    dest_dir=$(dirname "$2")
    if mkdir -p "$dest_dir" 2>/dev/null && [ -w "$dest_dir" ]; then
        install -m 0755 "$1" "$2"
    else
        as_root mkdir -p "$dest_dir"
        as_root install -m 0755 "$1" "$2"
    fi
}

if [ "$UNINSTALL" -eq 1 ]; then
    target="$PREFIX/$BIN"
    [ -e "$target" ] || die "$target does not exist"
    if [ -w "$PREFIX" ]; then rm -f "$target"; else as_root rm -f "$target"; fi
    info "Removed $target"
    exit 0
fi

os=$(uname -s)
arch=$(uname -m)
case "$os" in
    Linux)
        [ "$arch" = "x86_64" ] || die "only x86_64 is supported on Linux (detected: $arch)"
        platform="x86_64-linux"
        ;;
    Darwin)
        # El paquete de macOS es un binario universal (arm64 + x86_64).
        case "$arch" in
            arm64|x86_64) ;;
            *) die "unsupported architecture on macOS: $arch" ;;
        esac
        platform="universal-macos"
        ;;
    *) die "only Linux and macOS are supported (detected: $os)" ;;
esac

if command -v curl >/dev/null 2>&1; then
    fetch() { curl -fsSL "$1" -o "$2"; }
    fetch_stdout() { curl -fsSL "$1"; }
elif command -v wget >/dev/null 2>&1; then
    fetch() { wget -qO "$2" "$1"; }
    fetch_stdout() { wget -qO- "$1"; }
else
    die "curl or wget is required"
fi
# macOS no trae sha256sum; shasum -a 256 -c acepta el mismo formato.
if command -v sha256sum >/dev/null 2>&1; then
    sha256_check() { sha256sum -c "$1"; }
elif command -v shasum >/dev/null 2>&1; then
    sha256_check() { shasum -a 256 -c "$1"; }
else
    die "sha256sum or shasum is required"
fi
command -v tar >/dev/null 2>&1 || die "tar is required"

if [ -z "$VERSION" ]; then
    info "Looking up the latest release..."
    VERSION=$(fetch_stdout "https://api.github.com/repos/$REPO/releases/latest" \
        | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1) \
        || die "could not query the latest release"
    [ -n "$VERSION" ] || die "could not determine the latest release"
fi

case "$VERSION" in
    v*) ;;
    *) VERSION="v$VERSION" ;;
esac

name="$BIN-$VERSION-$platform"
base="https://github.com/$REPO/releases/download/$VERSION"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' INT TERM

info "Downloading $name.tar.gz..."
fetch "$base/$name.tar.gz" "$tmp/$name.tar.gz" || die "could not download $base/$name.tar.gz"
fetch "$base/$name.tar.gz.sha256" "$tmp/$name.tar.gz.sha256" || die "could not download the checksum"

# El .sha256 sale del mismo release que el binario: detecta una descarga
# corrupta o truncada, pero no prueba quién lo publicó. La confianza recae en
# el repositorio de GitHub y en HTTPS. Para probar el origen, los releases
# llevan una attestation de procedencia (ver README, "Verificar el binario").
info "Verifying checksum..."
(cd "$tmp" && sha256_check "$name.tar.gz.sha256" >/dev/null) || die "checksum mismatch, aborting"

tar -xzf "$tmp/$name.tar.gz" -C "$tmp"
[ -f "$tmp/$name/$BIN" ] || die "the package does not contain $BIN"

install_file "$tmp/$name/$BIN" "$PREFIX/$BIN"

info "Installed to $PREFIX/$BIN"
"$PREFIX/$BIN" --version || true
case ":$PATH:" in
    *":$PREFIX:"*) ;;
    *) info "Warning: $PREFIX is not in your PATH." ;;
esac
