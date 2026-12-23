#!/usr/bin/env bash
# Usage: scripts/run.sh <kernel-elf> [extra qemu args...]
# Cargo calls this on `cargo run`. Builds a Limine ISO (bootable by BIOS and UEFI) and boots it.
#   NIB_FIRMWARE=uefi   boot with UEFI firmware instead of BIOS
#   NIB_SERIAL=<dev>    where COM1 goes (default: stdio, i.e. this terminal)
#   LIMINE_DIR=<dir>    Limine boot files (default: Homebrew's limine package)
#   NIB_OVMF=<file>     UEFI firmware image (default: searched for, see find_ovmf)
set -euo pipefail

KERNEL="$1"; shift
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ISO_ROOT="$ROOT/target/iso_root"
ISO="$ROOT/target/nib.iso"

# --- Limine boot files ----------------------------------------------------------
if [[ -z "${LIMINE_DIR:-}" ]]; then
    if command -v brew >/dev/null; then
        LIMINE_DIR="$(brew --prefix limine)/share/limine"
    else
        echo "error: set LIMINE_DIR to your Limine folder (see README.md)" >&2
        exit 1
    fi
fi
# The `limine` tool: built inside LIMINE_DIR (Linux setup) or on PATH (Homebrew).
LIMINE_TOOL="limine"
[[ -x "$LIMINE_DIR/limine" ]] && LIMINE_TOOL="$LIMINE_DIR/limine"

# --- UEFI firmware (only for NIB_FIRMWARE=uefi) ------------------------------------
find_ovmf() {
    local candidates=(
        "$(command -v brew >/dev/null && brew --prefix qemu)/share/qemu/edk2-x86_64-code.fd"  # Homebrew
        /usr/share/qemu/edk2-x86_64-code.fd       # QEMU's own copy (Fedora, Arch, others)
        /usr/share/OVMF/OVMF_CODE_4M.fd           # Debian / Ubuntu (ovmf package)
        /usr/share/OVMF/OVMF_CODE.fd              # older Debian / Ubuntu
        /usr/share/edk2/ovmf/OVMF_CODE.fd         # Fedora (edk2-ovmf package)
        /usr/share/edk2/x64/OVMF_CODE.4m.fd       # Arch (edk2-ovmf package)
    )
    for f in "${candidates[@]}"; do
        [[ -f "$f" ]] && { echo "$f"; return; }
    done
    echo "error: no UEFI firmware found; install OVMF or set NIB_OVMF (see README.md)" >&2
    exit 1
}

# --- Build the ISO -----------------------------------------------------------------
rm -rf "$ISO_ROOT"
mkdir -p "$ISO_ROOT/boot/limine" "$ISO_ROOT/EFI/BOOT"
cp "$KERNEL" "$ISO_ROOT/boot/nib"
cp "$ROOT/limine.conf" "$ISO_ROOT/boot/limine/"
cp "$LIMINE_DIR"/limine-bios.sys "$LIMINE_DIR"/limine-bios-cd.bin "$LIMINE_DIR"/limine-uefi-cd.bin "$ISO_ROOT/boot/limine/"
cp "$LIMINE_DIR"/BOOTX64.EFI "$ISO_ROOT/EFI/BOOT/"

xorriso -as mkisofs -R -r -J \
    -b boot/limine/limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table \
    -hfsplus -apm-block-size 2048 \
    --efi-boot boot/limine/limine-uefi-cd.bin -efi-boot-part --efi-boot-image --protective-msdos-label \
    "$ISO_ROOT" -o "$ISO" 2>/dev/null
"$LIMINE_TOOL" bios-install "$ISO" 2>/dev/null

# --- Boot ----------------------------------------------------------------------------
FIRMWARE_ARGS=()
if [[ "${NIB_FIRMWARE:-bios}" == "uefi" ]]; then
    OVMF="${NIB_OVMF:-$(find_ovmf)}"
    FIRMWARE_ARGS=(-drive "if=pflash,format=raw,readonly=on,file=$OVMF")
fi

exec qemu-system-x86_64 -M q35 -m 256M -cdrom "$ISO" -serial "${NIB_SERIAL:-stdio}" "${FIRMWARE_ARGS[@]+"${FIRMWARE_ARGS[@]}"}" "$@"
