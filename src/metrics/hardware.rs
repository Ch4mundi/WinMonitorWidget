//! Hardware details that sysinfo does not know, read from WMI: the RAM modules, the disks
//! behind the volumes, and all physical network adapters, also unplugged ones.
//!
//! A WMI query takes up to 200 ms, so this must not run on the UI thread.

use std::collections::HashMap;
use std::fmt::Display;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use wmi::{WMIConnection, WMIResult};

use super::{
    Adapter, AdapterKind, Health, MemoryModule, MemoryModules, PhysicalDisk, Volume, or_log,
};

/// How soon a newly connected adapter shows up.
const ADAPTER_INTERVAL: Duration = Duration::from_secs(5);
/// How soon a change in the health of a disk shows up.
const DISK_INTERVAL: Duration = Duration::from_secs(600);

/// Keeps the WMI connections and the last answers. Must stay on the thread that created it.
pub struct HardwareCollector {
    storage: Option<WMIConnection>,
    network: Option<WMIConnection>,
    memory: Option<MemoryModules>,
    disks: Cached<HashMap<String, PhysicalDisk>>,
    adapters: Cached<Vec<PhysicalAdapter>>,
}

impl HardwareCollector {
    pub fn new() -> Self {
        Self {
            storage: or_log(
                "disk details",
                WMIConnection::with_namespace_path("ROOT\\Microsoft\\Windows\\Storage"),
            ),
            network: or_log(
                "network adapters",
                WMIConnection::with_namespace_path("ROOT\\StandardCimv2"),
            ),
            memory: or_log(
                "RAM modules",
                WMIConnection::new().and_then(|wmi| memory_modules(&wmi)),
            ),
            disks: Cached::new("disk details", DISK_INTERVAL),
            adapters: Cached::new("network adapters", ADAPTER_INTERVAL),
        }
    }

    pub fn memory_modules(&self) -> Option<&MemoryModules> {
        self.memory.as_ref()
    }

    /// Adds the physical disk to each volume.
    pub fn add_disks(&mut self, volumes: &mut [Volume]) {
        let Some(storage) = &self.storage else {
            return;
        };
        let mounts = volumes.iter().map(|volume| volume.mount.clone()).collect();
        let disks = self.disks.get(mounts, || physical_disks(storage));
        for volume in volumes {
            volume.disk = disks.and_then(|disks| disks.get(&volume.mount)).cloned();
        }
    }

    /// Completes the active interfaces with the details and the unplugged adapters.
    pub fn add_adapters(&mut self, interfaces: Vec<Adapter>) -> Vec<Adapter> {
        let Some(network) = &self.network else {
            return interfaces;
        };
        let names = interfaces.iter().map(|one| one.name.clone()).collect();
        let physical = self.adapters.get(names, || physical_adapters(network));
        merge(interfaces, physical.map(Vec::as_slice))
    }
}

/// An answer that is asked for again after some time, or at once when `key` changes: a new
/// volume or interface means that the hardware has changed.
struct Cached<T> {
    name: &'static str,
    max_age: Duration,
    key: Vec<String>,
    read_at: Option<Instant>,
    value: Option<T>,
    failing: bool,
}

impl<T> Cached<T> {
    fn new(name: &'static str, max_age: Duration) -> Self {
        Self {
            name,
            max_age,
            key: Vec::new(),
            read_at: None,
            value: None,
            failing: false,
        }
    }

    /// The last answer, also when a new one fails.
    fn get<E: Display>(
        &mut self,
        key: Vec<String>,
        read: impl FnOnce() -> Result<T, E>,
    ) -> Option<&T> {
        let fresh = self
            .read_at
            .is_some_and(|time| time.elapsed() < self.max_age);
        if !fresh || self.key != key {
            match read() {
                Ok(value) => {
                    self.value = Some(value);
                    self.failing = false;
                }
                Err(error) => {
                    // Once, not every few seconds
                    if !self.failing {
                        eprintln!("Cannot read {}: {error}", self.name);
                    }
                    self.failing = true;
                }
            }
            self.read_at = Some(Instant::now());
            self.key = key;
        }
        self.value.as_ref()
    }
}

/// A network adapter as WMI knows it.
#[derive(Clone, Debug)]
struct PhysicalAdapter {
    name: String,
    description: String,
    kind: AdapterKind,
    connected: bool,
    mac: String,
}

/// Joins the active interfaces from sysinfo with the physical adapters from WMI by name.
///
/// Interfaces that are not physical are left out: virtual switches, VPN and Bluetooth. Without
/// WMI, the interfaces stay as they are.
fn merge(interfaces: Vec<Adapter>, physical: Option<&[PhysicalAdapter]>) -> Vec<Adapter> {
    let Some(physical) = physical else {
        return interfaces;
    };
    let mut interfaces: HashMap<String, Adapter> = interfaces
        .into_iter()
        .map(|interface| (interface.name.clone(), interface))
        .collect();
    let mut adapters: Vec<Adapter> = physical
        .iter()
        .map(|adapter| {
            let interface = interfaces.remove(&adapter.name).unwrap_or_else(|| Adapter {
                name: adapter.name.clone(),
                kind: None,
                description: None,
                connected: adapter.connected,
                ipv4: None,
                mac: adapter.mac.clone(),
                down_bits: None,
                up_bits: None,
                down_per_s: 0.0,
                up_per_s: 0.0,
            });
            Adapter {
                kind: Some(adapter.kind),
                description: Some(adapter.description.clone()),
                ..interface
            }
        })
        .collect();
    // A fixed order, so rows only move when something is plugged in or out
    adapters.sort_by(|a, b| (!a.connected, a.kind, &a.name).cmp(&(!b.connected, b.kind, &b.name)));
    adapters
}

// ---------------------------------------------------------------------- queries

fn select<T: DeserializeOwned>(wmi: &WMIConnection, query: &str) -> WMIResult<Vec<T>> {
    wmi.raw_query(query)
}

fn memory_modules(wmi: &WMIConnection) -> WMIResult<MemoryModules> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Module {
        capacity: u64,
        #[serde(rename = "SMBIOSMemoryType")]
        kind: Option<u32>,
        speed: Option<u32>,
        configured_clock_speed: Option<u32>,
        manufacturer: Option<String>,
        part_number: Option<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Array {
        memory_devices: Option<u16>,
    }
    let modules: Vec<Module> = select(
        wmi,
        "SELECT Capacity, SMBIOSMemoryType, Speed, ConfiguredClockSpeed, Manufacturer, \
         PartNumber FROM Win32_PhysicalMemory",
    )?;
    let arrays: Vec<Array> = select(wmi, "SELECT MemoryDevices FROM Win32_PhysicalMemoryArray")?;
    let text = |value: Option<String>| value.unwrap_or_default().trim().to_string();
    Ok(MemoryModules {
        modules: modules
            .into_iter()
            .map(|module| MemoryModule {
                capacity: module.capacity,
                kind: module.kind.and_then(memory_kind),
                // The speed it runs at, not the highest it is made for
                speed: module.configured_clock_speed.or(module.speed),
                manufacturer: text(module.manufacturer),
                part_number: text(module.part_number),
            })
            .collect(),
        slots: arrays
            .iter()
            .filter_map(|array| array.memory_devices)
            .map(usize::from)
            .sum(),
    })
}

/// The physical disk of each drive letter ("C:").
fn physical_disks(wmi: &WMIConnection) -> WMIResult<HashMap<String, PhysicalDisk>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Disk {
        device_id: String,
        friendly_name: Option<String>,
        media_type: Option<u16>,
        bus_type: Option<u16>,
        health_status: Option<u16>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Partition {
        disk_number: u32,
        drive_letter: Option<String>,
    }
    let disks: Vec<Disk> = select(
        wmi,
        "SELECT DeviceId, FriendlyName, MediaType, BusType, HealthStatus FROM MSFT_PhysicalDisk",
    )?;
    let partitions: Vec<Partition> =
        select(wmi, "SELECT DiskNumber, DriveLetter FROM MSFT_Partition")?;
    let disks: HashMap<String, PhysicalDisk> = disks
        .into_iter()
        .map(|disk| {
            let details = PhysicalDisk {
                model: disk.friendly_name.unwrap_or_default().trim().to_string(),
                media: disk.media_type.and_then(media_name),
                bus: disk.bus_type.and_then(bus_name),
                health: disk.health_status.and_then(health),
            };
            (disk.device_id, details)
        })
        .collect();
    Ok(partitions
        .into_iter()
        .filter_map(|partition| {
            // A partition without a letter has the character 0
            let letter = partition.drive_letter?.chars().next()?;
            let disk = disks.get(&partition.disk_number.to_string())?;
            letter
                .is_ascii_alphabetic()
                .then(|| (format!("{letter}:"), disk.clone()))
        })
        .collect())
}

/// All physical Ethernet and WLAN adapters.
fn physical_adapters(wmi: &WMIConnection) -> WMIResult<Vec<PhysicalAdapter>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct NetAdapter {
        name: String,
        interface_description: Option<String>,
        ndis_physical_medium: Option<u32>,
        media_connect_state: Option<u32>,
        permanent_address: Option<String>,
    }
    let adapters: Vec<NetAdapter> = select(
        wmi,
        "SELECT Name, InterfaceDescription, NdisPhysicalMedium, MediaConnectState, \
         PermanentAddress FROM MSFT_NetAdapter WHERE HardwareInterface = TRUE",
    )?;
    Ok(adapters
        .into_iter()
        .filter_map(|adapter| {
            Some(PhysicalAdapter {
                kind: adapter_kind(adapter.ndis_physical_medium?)?,
                name: adapter.name,
                description: adapter.interface_description.unwrap_or_default(),
                connected: adapter.media_connect_state == Some(1),
                mac: mac_with_dashes(&adapter.permanent_address.unwrap_or_default()),
            })
        })
        .collect())
}

// ------------------------------------------------------------------------ codes

/// SMBIOSMemoryType
fn memory_kind(code: u32) -> Option<&'static str> {
    Some(match code {
        24 => "DDR3",
        26 => "DDR4",
        29 => "LPDDR3",
        30 => "LPDDR4",
        34 => "DDR5",
        35 => "LPDDR5",
        _ => return None,
    })
}

/// MediaType of MSFT_PhysicalDisk
fn media_name(code: u16) -> Option<&'static str> {
    match code {
        3 => Some("HDD"),
        4 => Some("SSD"),
        _ => None,
    }
}

/// BusType of MSFT_PhysicalDisk
fn bus_name(code: u16) -> Option<&'static str> {
    Some(match code {
        7 => "USB",
        8 => "RAID",
        10 => "SAS",
        11 => "SATA",
        12 => "SD",
        17 => "NVMe",
        _ => return None,
    })
}

/// HealthStatus of MSFT_PhysicalDisk
fn health(code: u16) -> Option<Health> {
    match code {
        0 => Some(Health::Healthy),
        1 => Some(Health::Warning),
        2 => Some(Health::Unhealthy),
        _ => None,
    }
}

/// NdisPhysicalMedium: the rest is Bluetooth, mobile broadband and the like
fn adapter_kind(code: u32) -> Option<AdapterKind> {
    match code {
        0 | 14 => Some(AdapterKind::Ethernet),
        1 | 9 => Some(AdapterKind::Wlan),
        _ => None,
    }
}

/// "00005E005317" as "00-00-5E-00-53-17".
fn mac_with_dashes(digits: &str) -> String {
    let digits: Vec<char> = digits.chars().collect();
    let pairs: Vec<String> = digits.chunks(2).map(|pair| pair.iter().collect()).collect();
    pairs.join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interface(name: &str) -> Adapter {
        Adapter {
            name: name.to_string(),
            kind: None,
            description: None,
            connected: true,
            ipv4: Some([192, 0, 2, 17].into()),
            mac: "00-00-5E-00-53-17".to_string(),
            down_bits: Some(325_000_000),
            up_bits: Some(390_000_000),
            down_per_s: 1000.0,
            up_per_s: 500.0,
        }
    }

    fn physical(name: &str, kind: AdapterKind, connected: bool) -> PhysicalAdapter {
        PhysicalAdapter {
            name: name.to_string(),
            description: format!("{name} hardware"),
            kind,
            connected,
            mac: "00-00-5E-00-53-99".to_string(),
        }
    }

    /// The adapters of the PC this was written on.
    fn this_pc() -> Vec<PhysicalAdapter> {
        vec![
            physical("WLAN 2", AdapterKind::Wlan, false),
            physical("WLAN", AdapterKind::Wlan, true),
            physical("Ethernet", AdapterKind::Ethernet, false),
        ]
    }

    fn names(adapters: &[Adapter]) -> Vec<&str> {
        adapters.iter().map(|one| one.name.as_str()).collect()
    }

    #[test]
    fn unplugged_adapters_follow_the_connected_ones() {
        let merged = merge(vec![interface("WLAN")], Some(&this_pc()));
        assert_eq!(names(&merged), ["WLAN", "Ethernet", "WLAN 2"]);

        let wlan = &merged[0];
        assert_eq!(wlan.kind, Some(AdapterKind::Wlan));
        assert_eq!(wlan.description.as_deref(), Some("WLAN hardware"));
        // Rates, address and speed are still those of the interface
        assert_eq!(wlan.down_per_s, 1000.0);
        assert_eq!(wlan.mac, "00-00-5E-00-53-17");

        let ethernet = &merged[1];
        assert!(!ethernet.connected);
        assert_eq!(ethernet.ipv4, None);
        assert_eq!(ethernet.mac, "00-00-5E-00-53-99");
    }

    #[test]
    fn interfaces_without_hardware_are_left_out() {
        let interfaces = vec![interface("vEthernet (WSL)"), interface("WLAN")];
        let merged = merge(interfaces, Some(&this_pc()));
        assert!(!names(&merged).contains(&"vEthernet (WSL)"));
    }

    #[test]
    fn without_wmi_the_interfaces_stay() {
        let merged = merge(vec![interface("WLAN")], None);
        assert_eq!(merged, vec![interface("WLAN")]);
    }

    #[test]
    fn cached_answers_are_read_again_when_the_key_changes() {
        let mut cached = Cached::new("test", Duration::from_secs(3600));
        let key = |name: &str| vec![name.to_string()];
        assert_eq!(cached.get(key("C:"), || ok(1)), Some(&1));
        assert_eq!(cached.get(key("C:"), || ok(2)), Some(&1));
        assert_eq!(cached.get(key("E:"), || ok(3)), Some(&3));
    }

    #[test]
    fn cached_answers_are_read_again_after_some_time() {
        let mut cached = Cached::new("test", Duration::ZERO);
        assert_eq!(cached.get(vec![], || ok(1)), Some(&1));
        assert_eq!(cached.get(vec![], || ok(2)), Some(&2));
    }

    #[test]
    fn a_failed_read_keeps_the_last_answer() {
        let mut cached = Cached::new("test", Duration::ZERO);
        assert_eq!(cached.get(vec![], || Err("no connection")), None);
        assert_eq!(cached.get(vec![], || ok(1)), Some(&1));
        assert_eq!(cached.get(vec![], || Err("no connection")), Some(&1));
    }

    fn ok(value: u32) -> Result<u32, &'static str> {
        Ok(value)
    }

    #[test]
    fn mac_addresses_get_dashes() {
        assert_eq!(mac_with_dashes("00005E005317"), "00-00-5E-00-53-17");
        assert_eq!(mac_with_dashes(""), "");
    }
}
