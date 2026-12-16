//! What the widget shows, as plain data.
//!
//! The cards only know these types, not where the values come from. Loads are fractions from
//! 0.0 to 1.0, like in `widgets.rs`; amounts are bytes, rates bytes per second.

mod gpu;
mod hardware;
mod system;

use std::fmt::Display;
use std::net::Ipv4Addr;

use gpu::GpuCollector;
use hardware::HardwareCollector;
use system::SystemCollector;

/// Reads all sources. Must stay on the thread that created it, and not on the UI thread: a
/// sample can take some 100 ms.
pub struct Collector {
    system: SystemCollector,
    gpu: Option<GpuCollector>,
    /// `None` until the second sample.
    hardware: Option<HardwareCollector>,
}

impl Collector {
    pub fn new() -> Self {
        Self {
            system: SystemCollector::new(),
            gpu: or_log("GPU", GpuCollector::new()),
            hardware: None,
        }
    }

    /// Reads everything. The first sample comes fast, but without loads, rates and hardware
    /// details, so the window has something to show while these are read.
    pub fn sample(&mut self) -> Snapshot {
        let first = !self.system.has_sampled();
        if !first && self.hardware.is_none() {
            self.hardware = Some(HardwareCollector::new());
        }
        let mut snapshot = self.system.sample();
        if let Some(gpu) = &mut self.gpu {
            snapshot.gpus = gpu.sample();
        }
        if let Some(hardware) = &mut self.hardware {
            snapshot.memory_modules = hardware.memory_modules().cloned();
            hardware.add_disks(&mut snapshot.volumes);
            snapshot.adapters = hardware.add_adapters(snapshot.adapters);
        }
        snapshot
    }
}

/// Logs a source that fails. Only its own values are missing then.
fn or_log<T>(name: &str, result: Result<T, impl Display>) -> Option<T> {
    result
        .inspect_err(|error| eprintln!("No values for {name}: {error}"))
        .ok()
}

/// All values of one moment. What a source cannot deliver is `None` or missing in its list.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// False for the first sample: its loads and rates are 0 because they need a previous one,
    /// and the hardware details are missing.
    pub complete: bool,
    pub host: String,
    pub cpu: Option<Cpu>,
    pub memory: Option<Memory>,
    pub memory_modules: Option<MemoryModules>,
    pub gpus: Vec<Gpu>,
    pub volumes: Vec<Volume>,
    pub adapters: Vec<Adapter>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cpu {
    pub brand: String,
    pub physical_cores: Option<usize>,
    /// The constant base clock. The current clock is not available from sysinfo.
    pub base_mhz: u64,
    pub total: f64,
    /// One load per logical CPU.
    pub logical: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Memory {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    /// The page file.
    pub swap_total: u64,
    pub swap_used: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemoryModules {
    pub modules: Vec<MemoryModule>,
    /// 0 if unknown.
    pub slots: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemoryModule {
    pub capacity: u64,
    /// "DDR4"
    pub kind: Option<&'static str>,
    /// In MT/s, e.g. 3200 for DDR4-3200.
    pub speed: Option<u32>,
    pub manufacturer: String,
    pub part_number: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gpu {
    pub name: String,
    /// The load of the busiest engine, like in Task Manager.
    pub load: Option<f64>,
    /// Memory of its own. An integrated GPU has almost none.
    pub dedicated_total: u64,
    pub dedicated_used: u64,
    /// The part of the RAM it may use.
    pub shared_total: u64,
    pub shared_used: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Volume {
    /// "C:", or the folder a volume is mounted in.
    pub mount: String,
    /// Empty if the volume has no name.
    pub label: String,
    pub file_system: String,
    pub total: u64,
    pub available: u64,
    pub read_per_s: f64,
    pub write_per_s: f64,
    pub disk: Option<PhysicalDisk>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PhysicalDisk {
    pub model: String,
    /// "SSD" or "HDD"
    pub media: Option<&'static str>,
    /// "NVMe"
    pub bus: Option<&'static str>,
    pub health: Option<Health>,
}

/// From good to bad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Health {
    Healthy,
    Warning,
    Unhealthy,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Adapter {
    pub name: String,
    pub kind: Option<AdapterKind>,
    /// The name of the hardware.
    pub description: Option<String>,
    pub connected: bool,
    pub ipv4: Option<Ipv4Addr>,
    pub mac: String,
    /// Link speed in bits per second.
    pub down_bits: Option<u64>,
    pub up_bits: Option<u64>,
    pub down_per_s: f64,
    pub up_per_s: f64,
}

/// In the order of the rows: Ethernet first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdapterKind {
    Ethernet,
    Wlan,
}
