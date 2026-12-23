# Changelog

All notable changes to `ux581-efi` are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [Unreleased] - 2026-12-23

### Fixed
- A failed kernel start now uninstalls the initrd `LoadFile2` protocol and frees its buffers before returning to the firmware.

## [0.1.0] - 2026-12-21

### Added
- Minimal `10 KB` (`6.1 KB .text`) zero-dependency `no_std` Rust PE32+ UEFI fallback bootloader (`x86_64-unknown-uefi`, `-Z build-std=core`, `-C panic=immediate-abort`, `-Z location-detail=none`).
- Linux 5.8+ `EFI_LOAD_FILE2_PROTOCOL` initrd handoff via `LINUX_EFI_INITRD_MEDIA_GUID` (`{5568e427-68fc-4f3d-ac74-ca555231cc68}`).
- Host unit tests covering ESP config parsing, UTF-16LE encoding, and UEFI 2.10 device path layout.
- GitHub Actions CI building and verifying the `PE32+` UEFI image on `x86_64-unknown-uefi`.
