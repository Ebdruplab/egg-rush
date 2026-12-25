#!/usr/bin/env bash
# Build from any directory. Game saves are never copied or removed.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

usage() {
    cat <<'HELP'
Usage: ./build.sh [--silent] [--test] [--run] [--windows] [--msi]
  default      Compile a release with sound for this computer.
  --silent     Omit the audio backend (no ALSA development files needed).
  --test       Run native release tests before compiling.
  --run        Launch the native build from the source directory.
  --windows    Cross-compile for 64-bit Windows using MinGW.
  --msi        Build the Windows x64 installer on Windows or WSL.
HELP
}
audio=(--features sound)
target=()
run=0
tests=0
msi=0
for option in "$@"; do
    case "$option" in
        --silent) audio=() ;;
        --test) tests=1 ;;
        --run) run=1 ;;
        --windows) target=(--target x86_64-pc-windows-gnu) ;;
        --msi) msi=1 ;;
        -h|--help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
done
for tool in cargo rustc; do
    command -v "$tool" >/dev/null || { echo "Missing $tool. Install Rust from https://rustup.rs/" >&2; exit 1; }
done
host=$(rustc -vV | tr -d '\r' | sed -n 's/^host: //p')
if (( msi )); then
    if [[ $host != *windows* ]]; then
        command -v wslpath >/dev/null || { echo '--msi requires Windows or WSL. Use --windows for a portable cross-build.' >&2; exit 2; }
        target=(--target x86_64-pc-windows-gnu)
    fi
    ps=pwsh.exe
    if ! command -v "$ps" >/dev/null; then ps=powershell.exe; fi
    command -v "$ps" >/dev/null || { echo 'Windows PowerShell is required to package the MSI.' >&2; exit 1; }
fi
if (( run && ${#target[@]} )); then
    echo '--run requires a native build.' >&2
    exit 2
fi
platform=${target[1]:-$host}
if [[ -z "$platform" ]]; then echo 'Cannot identify the Rust platform.' >&2; exit 1; fi
if (( tests )); then
    cargo test --locked --release ${audio[@]+"${audio[@]}"} --target-dir target
fi
cargo build --locked --release ${audio[@]+"${audio[@]}"} ${target[@]+"${target[@]}"} --target-dir target
binary=egg-rush
if [[ $platform == *windows* ]]; then binary=egg-rush.exe; fi
path=target/release
if (( ${#target[@]} )); then path=target/$platform/release; fi
out=dist/$platform
mkdir -p "$out"
cp "$path/$binary" "$out/$binary"
cp -R backgrounds clothes clothing-kit "$out/"
cp producers.txt honors.txt LICENSE "$out/"
mkdir -p "$out/fonts"
cp fonts/*.txt "$out/fonts/"
printf 'Game ready in %s/%s\n' "$PWD" "$out"
if (( msi )); then
    if [[ $host == *windows* ]]; then
        "$ps" -NoProfile -NonInteractive -File installer/build-msi.ps1 -Platform "$platform"
    else
        # Stage the Windows tools on a local drive. WSL's UNC share is a
        # network location for PowerShell and Windows Installer.
        temp=$("$ps" -NoProfile -NonInteractive -Command '[IO.Path]::GetTempPath()' | tr -d '\r')
        stage=$(mktemp -d "$(wslpath -u "$temp")/EggRush-build.XXXXXXXX")
        trap 'rm -f -- "$stage"/{build-msi.ps1,artwork.ps1,EggRush.wxs}; rmdir -- "$stage"' EXIT
        cp installer/{build-msi.ps1,artwork.ps1,EggRush.wxs} "$stage/"
        "$ps" -NoProfile -NonInteractive -File "$(wslpath -w "$stage/build-msi.ps1")" \
            -Platform "$platform" -ProjectRoot "$(wslpath -w "$PWD")" -Version "${EGG_RUSH_VERSION:-}"
    fi
fi
if (( run )); then exec "$path/$binary"; fi
