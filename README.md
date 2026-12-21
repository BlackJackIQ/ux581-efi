# ux581-efi

[![CI](https://github.com/BlackJackIQ/ux581-efi/actions/workflows/ci.yml/badge.svg)](https://github.com/BlackJackIQ/ux581-efi/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/BlackJackIQ/ux581-efi)](https://github.com/BlackJackIQ/ux581-efi/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Minimal, zero-dependency `no_std` Rust UEFI fallback bootloader (`PE32+ EFI_APPLICATION`, `10 KB` / `6.1 KB .text`) for **Arch Linux EFISTUB + Linux 5.8+ `EFI_LOAD_FILE2_PROTOCOL` initrd** on ASUS ZenBook Pro Duo UX581GV. See [CHANGELOG.md](CHANGELOG.md) for release history.

## Design

- **Zero external crates:** raw UEFI 2.10 C ABI bindings (`EFI_BOOT_SERVICES`, `EFI_LOADED_IMAGE_PROTOCOL`, `EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`, `EFI_LOAD_FILE2_PROTOCOL`) built with Rust nightly + `-Z build-std=core`.
- **Modern Linux initrd handoff:** registers `LINUX_EFI_INITRD_MEDIA_GUID` (`{5568e427-68fc-4f3d-ac74-ca555231cc68}`) with `EFI_LOAD_FILE2_PROTOCOL`, passing the `initramfs` image in memory without `initrd=` legacy path parsing.
- **Simple ESP config (`\ux581-efi.cfg`):**
  ```ini
  kernel=\vmlinuz-linux-ux581gv
  initrd=\initramfs-linux-ux581gv.img
  options=root=UUID=... ro rootwait rootfstype=ext4 quiet
  ```

## Building & Testing

```bash
# Run host unit tests for config parser, UTF-16LE encoder & UEFI device path layout
cargo test

# Build PE32+ UEFI binary (x86_64-unknown-uefi, -Z build-std=core + immediate-abort, 6.1 KB .text / 10 KB PE32+)
RUSTFLAGS="-Z unstable-options -C panic=immediate-abort -Z location-detail=none" \
  cargo +nightly build --release --target x86_64-unknown-uefi -Z build-std=core
```

## Related Repositories

- [`BlackJackIQ/ux581-rs`](https://github.com/BlackJackIQ/ux581-rs)
- [`BlackJackIQ/ux581-linux-stack`](https://github.com/BlackJackIQ/ux581-linux-stack)
- [`BlackJackIQ/ux581-gnome-shell-51`](https://github.com/BlackJackIQ/ux581-gnome-shell-51)

## License

MIT — see [LICENSE](LICENSE).
