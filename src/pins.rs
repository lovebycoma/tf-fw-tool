//! Device constants (downloaded Loader and Zadig, PLF02WH partition table).

use crate::download::Pinned;

/// RK3399 Loader (DDR init + usbplug), loaded into RAM from MaskROM only; never written to eMMC.
/// The stock Loader returns 0xCC for some regions, so backups and writes always use this one.
pub const LOADER: Pinned = Pinned {
    name: "rk3399_loader_v1.30.130.bin",
    url: "https://raw.githubusercontent.com/ophub/u-boot/main/u-boot/rockchip/sz3390/rk3399_loader_v1.30.130.bin",
    sha256: "e7ea515e2185c67946268ccf2f2aa85d581fc1a69eb40c0b3ec634499178963a",
};

/// WinUSB driver installer for Windows (libwdi Zadig 2.9, 2024-06-13).
pub const ZADIG: Pinned = Pinned {
    name: "zadig-2.9.exe",
    url: "https://github.com/pbatard/libwdi/releases/download/v1.5.1/zadig-2.9.exe",
    sha256: "4ecaa95df3da3621486a043aef8b3050b8bafe7c901402871e816229ef82039b",
};

/// Partition table read from a PLF02WH (name, start, count; 512-byte sectors). A mismatch only warns.
pub const KNOWN_LAYOUT: &[(&str, u64, u64)] = &[
    ("security", 0x2000, 0x2000),
    ("uboot", 0x4000, 0x2000),
    ("trust", 0x6000, 0x2000),
    ("misc", 0x8000, 0x2000),
    ("dtbo", 0xa000, 0x2000),
    ("vbmeta", 0xc000, 0x800),
    ("boot", 0xc800, 0x14000),
    ("recovery", 0x20800, 0x3c000),
    ("backup", 0x5c800, 0xc0000),
    ("cache", 0x11c800, 0xc0000),
    ("metadata", 0x1dc800, 0x8000),
    ("baseparameter", 0x1e4800, 0x800),
    ("super", 0x1e5000, 0x400000),
    ("userdata", 0x5e5000, 0x173afc0),
];

/// Stock super size (2 GiB).
pub const STOCK_SUPER_SIZE: u64 = 2 << 30;
/// ro.product.vendor.device of the stock vendor.
pub const STOCK_VENDOR_DEVICES: &[&str] = &["TOSS_Front", "TOSS_Terminal"];
