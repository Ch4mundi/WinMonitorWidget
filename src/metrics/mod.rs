//! What the widget shows, as plain data.
//!
//! The cards only know these types, not where the values come from. Loads are fractions from
//! 0.0 to 1.0, like in `widgets.rs`; amounts are bytes, rates bytes per second.

mod system;

use std::net::Ipv4Addr;

pub use system::SystemCollector;

/// All values of one moment. What a source cannot deliver is `None` or missing in its list.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub host: String,
    pub cpu: Option<Cpu>,
    pub memory: Option<Memory>,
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
}

#[derive(Clone, Debug, PartialEq)]
pub struct Adapter {
    pub name: String,
    pub connected: bool,
    pub ipv4: Option<Ipv4Addr>,
    pub mac: String,
    /// Link speed in bits per second.
    pub down_bits: Option<u64>,
    pub up_bits: Option<u64>,
    pub down_per_s: f64,
    pub up_per_s: f64,
}
