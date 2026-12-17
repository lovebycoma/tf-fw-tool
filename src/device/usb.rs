//! Low-level Rockchip rockusb access (pure Rust, nusb); works on Linux and Windows without rkdeveloptool.
//!
//! - Mode is detected from USB descriptors only, never by command: bcdUSB bit0 = 1 is Loader, 0 is MaskROM
//!   (same rule as rkdeveloptool RKScan.cpp). The MaskROM bootrom ignores bulk commands until a RAM Loader
//!   is loaded, so never send them blindly.
//! - The rockusb crate's nusb transport has no timeout and hangs forever on an unresponsive device,
//!   so only its protocol (rockusb::operation) is used, with our own timed transport.

use anyhow::{Context, Result, anyhow, bail};
use nusb::MaybeFuture;
use nusb::transfer::{Buffer, Bulk, ControlOut, ControlType, In, Out, Recipient, TransferError};
use rockfile::boot::{RkBootEntry, RkBootEntryBytes, RkBootHeader, RkBootHeaderBytes, RkBootHeaderEntry};
use rockusb::device::{Device, Error as RkError, Transport};
use rockusb::operation::{OperationSteps, UsbStep};
pub use rockusb::protocol::ResetOpcode;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub const RK_VID: u16 = 0x2207;
pub const RK_PID: u16 = 0x330c;
/// Sectors per transfer (same as rkdeveloptool DEFAULT_RW_LBA, 64 KiB).
pub const CHUNK_SECTORS: u64 = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    None,
    Loader,
    Maskrom,
    /// More than one connected
    Multiple,
    /// Windows: not bound to the WinUSB driver
    NoDriver,
}

impl Mode {
    /// i18n key
    pub fn key(self) -> &'static str {
        match self {
            Mode::None => "device-none",
            Mode::Loader => "device-loader",
            Mode::Maskrom => "device-maskrom",
            Mode::Multiple => "device-multiple",
            Mode::NoDriver => "device-nodriver",
        }
    }
    pub fn present(self) -> bool {
        matches!(self, Mode::Loader | Mode::Maskrom)
    }
}

fn rk_devices() -> Vec<nusb::DeviceInfo> {
    nusb::list_devices().wait().map(|it| it.filter(|d| d.vendor_id() == RK_VID && d.product_id() == RK_PID).collect()).unwrap_or_default()
}

/// Whether the WinUSB driver is bound (Windows).
#[cfg(windows)]
fn driver_ok(d: &nusb::DeviceInfo) -> bool {
    d.driver().is_some_and(|s| s.eq_ignore_ascii_case("winusb"))
}
#[cfg(not(windows))]
fn driver_ok(_d: &nusb::DeviceInfo) -> bool {
    true
}

/// Connection state from descriptors only (does not open; always safe).
pub fn detect() -> Mode {
    let list = rk_devices();
    match list.as_slice() {
        [] => Mode::None,
        [d] if !driver_ok(d) => Mode::NoDriver,
        [d] if d.usb_version() & 1 == 1 => Mode::Loader,
        [_] => Mode::Maskrom,
        _ => Mode::Multiple,
    }
}

/// Failure kinds when opening the device.
#[derive(Debug)]
pub enum OpenError {
    NotFound,
    /// Linux: no permission on the /dev/bus/usb node
    Permission,
    Other(String),
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenError::NotFound => write!(f, "device not found"),
            OpenError::Permission => write!(f, "permission denied"),
            OpenError::Other(s) => write!(f, "{s}"),
        }
    }
}

/// rockusb transport with timeouts.
pub struct Tp {
    iface: nusb::Interface,
    ep_in: nusb::Endpoint<Bulk, In>,
    ep_out: nusb::Endpoint<Bulk, Out>,
    /// Milliseconds; shared with Rk, which changes it.
    timeout_ms: Arc<AtomicU64>,
}

impl Tp {
    fn timeout(&self) -> Duration {
        Duration::from_millis(self.timeout_ms.load(Ordering::Relaxed))
    }
}

impl Transport for Tp {
    type TransportError = TransferError;

    fn handle_operation<O, T>(&mut self, mut op: O) -> Result<T, RkError<TransferError>>
    where
        O: OperationSteps<T>,
    {
        loop {
            match op.step() {
                UsbStep::WriteBulk { data } => {
                    let c = self.ep_out.transfer_blocking(data.to_vec().into(), self.timeout());
                    c.into_result().map_err(RkError::UsbError)?;
                }
                UsbStep::ReadBulk { data } => {
                    // IN request length must be a multiple of the max packet size.
                    let len = data.len().next_multiple_of(self.ep_in.max_packet_size());
                    let c = self.ep_in.transfer_blocking(Buffer::new(len), self.timeout());
                    let buf = c.into_result().map_err(RkError::UsbError)?;
                    let n = data.len().min(buf.len());
                    data[..n].copy_from_slice(&buf[..n]);
                }
                UsbStep::WriteControl { request_type, request, value, index, data } => {
                    let control_type = match (request_type >> 5) & 3 {
                        1 => ControlType::Class,
                        2 => ControlType::Vendor,
                        _ => ControlType::Standard,
                    };
                    let recipient = match request_type & 0x1f {
                        1 => Recipient::Interface,
                        2 => Recipient::Endpoint,
                        3 => Recipient::Other,
                        _ => Recipient::Device,
                    };
                    let req = ControlOut { control_type, recipient, request, value, index, data };
                    self.iface.control_out(req, self.timeout()).wait().map_err(RkError::UsbError)?;
                }
                UsbStep::Finished(r) => return r.map_err(RkError::OperationError),
            }
        }
    }
}

fn map_open(e: nusb::Error) -> OpenError {
    if e.kind() == nusb::ErrorKind::PermissionDenied { OpenError::Permission } else { OpenError::Other(e.to_string()) }
}

/// Open device.
pub struct Rk {
    dev: Device<Tp>,
    timeout_ms: Arc<AtomicU64>,
}

fn rkerr(what: &str, e: RkError<TransferError>) -> anyhow::Error {
    anyhow!("{what}: {e}")
}

impl Rk {
    /// Opens the only rockusb device.
    pub fn open() -> Result<Rk, OpenError> {
        let list = rk_devices();
        let info = match list.as_slice() {
            [] => return Err(OpenError::NotFound),
            [d] => d.clone(),
            _ => return Err(OpenError::Other("more than one Rockchip device".into())),
        };
        let dev = info.open().wait().map_err(map_open)?;
        let mut found = None;
        for config in dev.configurations() {
            for alt in config.interface_alt_settings() {
                let ep = |dir| alt.endpoints().find(|e| e.direction() == dir && e.transfer_type() == nusb::descriptors::TransferType::Bulk);
                if let (Some(i), Some(o)) = (ep(nusb::transfer::Direction::In), ep(nusb::transfer::Direction::Out)) {
                    found = Some((alt.interface_number(), i.address(), o.address()));
                }
            }
        }
        let (num, ia, oa) = found.ok_or_else(|| OpenError::Other("no bulk endpoints".into()))?;
        let iface = dev.claim_interface(num).wait().map_err(map_open)?;
        let ep_in = iface.endpoint::<Bulk, In>(ia).map_err(map_open)?;
        let ep_out = iface.endpoint::<Bulk, Out>(oa).map_err(map_open)?;
        let timeout_ms = Arc::new(AtomicU64::new(20_000));
        let tp = Tp { iface, ep_in, ep_out, timeout_ms: timeout_ms.clone() };
        Ok(Rk { dev: Device::new(tp), timeout_ms })
    }

    /// Briefly checks that the Loader (incl. usbplug) responds; returns (direct_lba, read_lba).
    pub fn capability(&mut self, timeout: Duration) -> Result<(bool, bool)> {
        let old = self.timeout_ms.swap(timeout.as_millis() as u64, Ordering::Relaxed);
        let r = self.dev.capability();
        self.timeout_ms.store(old, Ordering::Relaxed);
        let c = r.map_err(|e| rkerr("capability", e))?;
        Ok((c.direct_lba(), c.read_lba()))
    }

    /// Total eMMC sectors.
    pub fn flash_sectors(&mut self) -> Result<u64> {
        Ok(self.dev.flash_info().map_err(|e| rkerr("flash_info", e))?.sectors() as u64)
    }

    /// Loads the RAM Loader from MaskROM (no eMMC write; same as rkdeveloptool `db`).
    pub fn download_boot(&mut self, loader: &[u8]) -> Result<()> {
        if loader.len() < 102 {
            bail!("loader file too small");
        }
        let mut hdr: RkBootHeaderBytes = [0; 102];
        hdr.copy_from_slice(&loader[..102]);
        let header = RkBootHeader::from_bytes(&hdr).ok_or_else(|| anyhow!("bad loader header"))?;
        self.download_entry(header.entry_471, 0x471, loader)?;
        self.download_entry(header.entry_472, 0x472, loader)?;
        Ok(())
    }

    fn download_entry(&mut self, h: RkBootHeaderEntry, code: u16, file: &[u8]) -> Result<()> {
        for i in 0..h.count as usize {
            let off = h.offset as usize + h.size as usize * i;
            let mut eb: RkBootEntryBytes = [0; 57];
            eb.copy_from_slice(file.get(off..off + 57).context("loader entry out of range")?);
            let entry = RkBootEntry::from_bytes(&eb);
            let d0 = entry.data_offset as usize;
            let data = file.get(d0..d0 + entry.data_size as usize).context("loader data out of range")?;
            self.dev.write_maskrom_area(code, data).map_err(|e| rkerr("maskrom download", e))?;
            if entry.data_delay > 0 {
                std::thread::sleep(Duration::from_millis(entry.data_delay as u64));
            }
        }
        Ok(())
    }

    /// Fills buf from sector `start` (multiple of 512, at most CHUNK_SECTORS sectors).
    pub fn read(&mut self, start: u64, buf: &mut [u8]) -> Result<()> {
        let n = self.dev.read_lba(lba(start)?, buf).map_err(|e| rkerr("read_lba", e))?;
        if n as usize != buf.len() {
            bail!("read_lba: short read at sector {start} ({n} of {} bytes)", buf.len());
        }
        Ok(())
    }

    /// Writes data at sector `start` (multiple of 512, at most CHUNK_SECTORS sectors).
    pub fn write(&mut self, start: u64, data: &[u8]) -> Result<()> {
        let n = self.dev.write_lba(lba(start)?, data).map_err(|e| rkerr("write_lba", e))?;
        if n as usize != data.len() {
            bail!("write_lba: short write at sector {start} ({n} of {} bytes)", data.len());
        }
        Ok(())
    }

    pub fn reset(&mut self, op: ResetOpcode) -> Result<()> {
        self.dev.reset_device(op).map_err(|e| rkerr("reset", e))
    }
}

fn lba(s: u64) -> Result<u32> {
    u32::try_from(s).map_err(|_| anyhow!("sector {s} out of range"))
}
