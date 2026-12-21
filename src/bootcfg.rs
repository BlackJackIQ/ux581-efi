#![cfg_attr(not(test), no_std)]

pub const MAX_PATH_LEN: usize = 256;
pub const MAX_OPTS_LEN: usize = 1024;

pub const DEFAULT_KERNEL: &str = "\\vmlinuz-linux-ux581gv";
pub const DEFAULT_INITRD: &str = "\\initramfs-linux-ux581gv.img";
pub const DEFAULT_OPTIONS: &str = "ro rootwait rootfstype=ext4 quiet loglevel=2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedStr<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> FixedStr<N> {
    pub const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    pub fn from_str_trunc(s: &str) -> Self {
        let mut out = Self::new();
        out.set(s);
        out
    }

    pub fn set(&mut self, s: &str) {
        let bytes = s.as_bytes();
        let n = bytes.len().min(N);
        self.buf[..n].copy_from_slice(&bytes[..n]);
        self.len = n;
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootConfig {
    pub kernel: FixedStr<MAX_PATH_LEN>,
    pub initrd: FixedStr<MAX_PATH_LEN>,
    pub options: FixedStr<MAX_OPTS_LEN>,
}

impl BootConfig {
    pub fn defaults() -> Self {
        Self {
            kernel: FixedStr::from_str_trunc(DEFAULT_KERNEL),
            initrd: FixedStr::from_str_trunc(DEFAULT_INITRD),
            options: FixedStr::from_str_trunc(DEFAULT_OPTIONS),
        }
    }

    /// Parse UTF-8 `ux581-efi.cfg` (`kernel=...`, `initrd=...`, `options=...`).
    /// Forward slashes in `kernel`/`initrd` are normalized to UEFI backslashes.
    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::defaults();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match key {
                "kernel" | "linux" if !val.is_empty() => {
                    cfg.kernel = normalize_uefi_path(val);
                }
                "initrd" => {
                    if val.is_empty() || val == "none" {
                        cfg.initrd = FixedStr::new();
                    } else {
                        cfg.initrd = normalize_uefi_path(val);
                    }
                }
                "options" if !val.is_empty() => {
                    cfg.options = FixedStr::from_str_trunc(val);
                }
                _ => {}
            }
        }
        cfg
    }
}

pub fn normalize_uefi_path(s: &str) -> FixedStr<MAX_PATH_LEN> {
    let mut out = FixedStr::<MAX_PATH_LEN>::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    if !bytes.is_empty() && bytes[0] != b'\\' && bytes[0] != b'/' && out.len < MAX_PATH_LEN {
        out.buf[out.len] = b'\\';
        out.len += 1;
    }
    while i < bytes.len() && out.len < MAX_PATH_LEN {
        let b = if bytes[i] == b'/' { b'\\' } else { bytes[i] };
        out.buf[out.len] = b;
        out.len += 1;
        i += 1;
    }
    out
}

/// Encode ASCII/UTF-8 text into NUL-terminated UTF-16LE buffer.
/// Returns the number of `u16` code units written INCLUDING the trailing NUL.
pub fn encode_utf16_nul(s: &str, out: &mut [u16]) -> usize {
    if out.is_empty() {
        return 0;
    }
    let max_chars = out.len() - 1;
    let mut n = 0usize;
    for ch in s.chars() {
        let mut tmp = [0u16; 2];
        let units = ch.encode_utf16(&mut tmp);
        if n + units.len() > max_chars {
            break;
        }
        for &u in units.iter() {
            out[n] = u;
            n += 1;
        }
    }
    out[n] = 0;
    n + 1
}

/// Build the 24-byte Linux 5.8+ UEFI Initrd Vendor Media Device Path:
/// Media (0x04) / Vendor (0x03) / Length 20 / LINUX_EFI_INITRD_MEDIA_GUID + End (0x7F, 0xFF, 4).
pub const fn build_linux_initrd_device_path() -> [u8; 24] {
    // LINUX_EFI_INITRD_MEDIA_GUID = {5568e427-68fc-4f3d-ac74-ca555231cc68}
    [
        0x04, 0x03, 0x14, 0x00, // MEDIA_DEVICE_PATH, MEDIA_VENDOR_DP, len=20
        0x27, 0xe4, 0x68, 0x55, // Data1 LE
        0xfc, 0x68, // Data2 LE
        0x3d, 0x4f, // Data3 LE
        0xac, 0x74, 0xca, 0x55, 0x52, 0x31, 0xcc, 0x68, // Data4
        0x7f, 0xff, 0x04, 0x00, // END_DEVICE_PATH_TYPE, END_ENTIRE_DEVICE_PATH_SUBTYPE, len=4
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_config_and_normalizes_paths() {
        let cfg = BootConfig::parse(
            "# comment\n\
             kernel=/vmlinuz-linux-ux581gv\n\
             initrd=initramfs-linux-ux581gv.img\n\
             options=root=UUID=abc ro quiet\n",
        );
        assert_eq!(cfg.kernel.as_str(), "\\vmlinuz-linux-ux581gv");
        assert_eq!(cfg.initrd.as_str(), "\\initramfs-linux-ux581gv.img");
        assert_eq!(cfg.options.as_str(), "root=UUID=abc ro quiet");

        let no_initrd = BootConfig::parse("initrd=none\n");
        assert!(no_initrd.initrd.is_empty());
        assert_eq!(no_initrd.kernel.as_str(), DEFAULT_KERNEL);
    }

    #[test]
    fn encodes_utf16_with_nul_and_truncates_safely() {
        let mut buf = [0u16; 8];
        let n = encode_utf16_nul("ro quiet", &mut buf);
        assert_eq!(n, 8);
        assert_eq!(buf[7], 0);
        assert_eq!(buf[0], b'r' as u16);

        let mut exact = [0u16; 4];
        assert_eq!(encode_utf16_nul("abc", &mut exact), 4);
        assert_eq!(exact, [b'a' as u16, b'b' as u16, b'c' as u16, 0]);
    }

    #[test]
    fn linux_initrd_device_path_layout_matches_uefi_spec() {
        let dp = build_linux_initrd_device_path();
        assert_eq!(dp.len(), 24);
        assert_eq!(&dp[0..4], &[0x04, 0x03, 20, 0]);
        assert_eq!(&dp[20..24], &[0x7f, 0xff, 4, 0]);
    }
}
