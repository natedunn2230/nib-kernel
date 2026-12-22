#!/usr/bin/env bash
# Usage: scripts/run.sh <kernel-elf> [extra qemu args...]
# Cargo calls this on `cargo run`. Builds a Limine ISO (bootable by BIOS and UEFI) and boots it.
#   NIB_FIRMWARE=uefi   boot with UEFI firmware instead of BIOS
#   NIB_SERIAL=<dev>    where COM1 goes (default: stdio, i.e. this terminal)
set -euo pipefail

KERNEL="$1"; shift
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ISO_ROOT="$ROOT/target/iso_root"
ISO="$ROOT/target/nib.iso"
LIMINE_DIR="${LIMINE_DIR:-$(brew --prefix limine)/share/limine}"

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
limine bios-install "$ISO" 2>/dev/null

FIRMWARE_ARGS=()
if [[ "${NIB_FIRMWARE:-bios}" == "uefi" ]]; then
    FIRMWARE_ARGS=(-drive "if=pflash,format=raw,readonly=on,file=$(brew --prefix qemu)/share/qemu/edk2-x86_64-code.fd")
fi

exec qemu-system-x86_64 -M q35 -m 256M -cdrom "$ISO" -serial "${NIB_SERIAL:-stdio}" "${FIRMWARE_ARGS[@]+"${FIRMWARE_ARGS[@]}"}" "$@"
