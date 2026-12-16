//! CPU, memory, volumes and active network adapters, read with sysinfo.

use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Instant;

use sysinfo::{Disks, InterfaceOperationalState, MacAddr, Networks, System};

use super::{Adapter, Cpu, Memory, Snapshot, Volume, or_log};

/// Keeps the sources open, because loads and rates are differences between two samples.
pub struct SystemCollector {
    host: String,
    physical_cores: Option<usize>,
    system: Option<System>,
    disks: Option<Disks>,
    networks: Option<Networks>,
    disk_rates: Rates,
    network_rates: Rates,
    last_sample: Instant,
    has_sampled: bool,
}

impl SystemCollector {
    /// Opens all sources. One that fails only leaves its own values empty.
    pub fn new() -> Self {
        Self {
            host: System::host_name().unwrap_or_else(|_| "This PC".to_string()),
            physical_cores: System::physical_core_count().ok(),
            system: or_log("CPU and memory", System::new()),
            disks: or_log("disks", Disks::new()),
            networks: or_log("network", Networks::new()),
            disk_rates: Rates::default(),
            network_rates: Rates::default(),
            last_sample: Instant::now(),
            has_sampled: false,
        }
    }

    pub fn has_sampled(&self) -> bool {
        self.has_sampled
    }

    /// Reads everything. Loads and rates of the first sample are 0: they need a previous one.
    pub fn sample(&mut self) -> Snapshot {
        // Samples can be late, so the rates use the time that really passed
        let seconds = self.last_sample.elapsed().as_secs_f64();
        self.last_sample = Instant::now();
        let complete = std::mem::replace(&mut self.has_sampled, true);

        Snapshot {
            complete,
            host: self.host.clone(),
            volumes: self.volumes(seconds),
            adapters: self.adapters(seconds),
            cpu: self.cpu(complete),
            memory: self.memory(),
            memory_modules: None,
            gpus: Vec::new(),
        }
    }

    fn cpu(&mut self, has_previous: bool) -> Option<Cpu> {
        let system = self.system.as_mut()?;
        system.refresh_cpu_all();
        let first = system.cpus().first()?;
        // Without a previous sample, sysinfo reports a full load
        let load = |percent: f32| if has_previous { fraction(percent) } else { 0.0 };
        Some(Cpu {
            brand: first.brand().trim().to_string(),
            physical_cores: self.physical_cores,
            base_mhz: first.frequency(),
            total: load(system.global_cpu_usage()),
            logical: system.cpus().iter().map(|cpu| load(cpu.usage())).collect(),
        })
    }

    fn memory(&mut self) -> Option<Memory> {
        let system = self.system.as_mut()?;
        system.refresh_memory();
        Some(Memory {
            total: system.total_memory(),
            used: system.used_memory(),
            available: system.available_memory(),
            swap_total: system.total_swap(),
            swap_used: system.used_swap(),
        })
    }

    fn volumes(&mut self, seconds: f64) -> Vec<Volume> {
        let Some(disks) = self.disks.as_mut() else {
            return Vec::new();
        };
        disks.refresh(true);
        let mut volumes: Vec<Volume> = disks
            .iter()
            // An empty card reader has a drive letter, but no size
            .filter(|disk| disk.total_space() > 0)
            .map(|disk| Volume {
                mount: mount_name(&disk.mount_point().to_string_lossy()),
                label: disk.name().to_string_lossy().into_owned(),
                file_system: disk.file_system().to_string_lossy().into_owned(),
                total: disk.total_space(),
                available: disk.available_space(),
                read_per_s: 0.0,
                write_per_s: 0.0,
                disk: None,
            })
            .collect();
        // Not the differences from sysinfo: for a disk that was just plugged in, they contain
        // everything it has transferred so far
        let totals = disks
            .iter()
            .map(|disk| {
                let usage = disk.usage();
                (
                    mount_name(&disk.mount_point().to_string_lossy()),
                    [usage.total_read_bytes, usage.total_written_bytes],
                )
            })
            .collect();
        let rates = self.disk_rates.update(totals, seconds);
        for volume in &mut volumes {
            if let Some([read, write]) = rates.get(&volume.mount) {
                volume.read_per_s = *read;
                volume.write_per_s = *write;
            }
        }
        volumes.sort_by(|a, b| a.mount.cmp(&b.mount));
        volumes
    }

    fn adapters(&mut self, seconds: f64) -> Vec<Adapter> {
        let Some(networks) = self.networks.as_mut() else {
            return Vec::new();
        };
        networks.refresh(true);
        let totals = networks
            .iter()
            .map(|(name, data)| {
                (
                    name.to_string_lossy().into_owned(),
                    [data.total_received(), data.total_transmitted()],
                )
            })
            .collect();
        let rates = self.network_rates.update(totals, seconds);
        let mut adapters: Vec<Adapter> = networks
            .iter()
            .map(|(name, data)| {
                let name = name.to_string_lossy().into_owned();
                let [down_per_s, up_per_s] = rates.get(&name).copied().unwrap_or_default();
                Adapter {
                    connected: matches!(data.operational_state(), InterfaceOperationalState::Up),
                    ipv4: data.ip_networks().iter().find_map(|ip| match ip.addr {
                        IpAddr::V4(address) => Some(address),
                        IpAddr::V6(_) => None,
                    }),
                    mac: mac_text(data.mac_address()),
                    down_bits: data.receive_link_speed(),
                    up_bits: data.transmit_link_speed(),
                    down_per_s,
                    up_per_s,
                    name,
                    kind: None,
                    description: None,
                }
            })
            .collect();
        // They come from a map in random order, and rows must not jump
        adapters.sort_by(|a, b| a.name.cmp(&b.name));
        adapters
    }
}

/// Turns byte counters that only grow into bytes per second.
#[derive(Default)]
struct Rates {
    previous: HashMap<String, [u64; 2]>,
}

impl Rates {
    /// Returns the rates since the last call. Something new has the rate 0, and so has a
    /// counter that started again (an adapter that was reset).
    fn update(
        &mut self,
        totals: HashMap<String, [u64; 2]>,
        seconds: f64,
    ) -> HashMap<String, [f64; 2]> {
        let rate = |now: u64, before: u64| {
            if seconds > 0.0 {
                now.saturating_sub(before) as f64 / seconds
            } else {
                0.0
            }
        };
        let rates = totals
            .iter()
            .map(|(name, now)| {
                let before = self.previous.get(name).unwrap_or(now);
                let rates = [rate(now[0], before[0]), rate(now[1], before[1])];
                (name.clone(), rates)
            })
            .collect();
        self.previous = totals;
        rates
    }
}

/// 0 to 100 percent as 0.0 to 1.0.
fn fraction(percent: f32) -> f64 {
    f64::from(percent / 100.0).clamp(0.0, 1.0)
}

/// `C:\` becomes "C:", as Windows shows it.
fn mount_name(path: &str) -> String {
    path.trim_end_matches('\\').to_string()
}

/// "00-00-5E-00-53-17", as Windows shows it.
fn mac_text(mac: MacAddr) -> String {
    mac.0.map(|byte| format!("{byte:02X}")).join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(entries: &[(&str, [u64; 2])]) -> HashMap<String, [u64; 2]> {
        entries
            .iter()
            .map(|(name, bytes)| (name.to_string(), *bytes))
            .collect()
    }

    #[test]
    fn rates_use_the_elapsed_time() {
        let mut rates = Rates::default();
        rates.update(totals(&[("C:", [1000, 500])]), 1.0);
        let result = rates.update(totals(&[("C:", [5000, 600])]), 2.0);
        assert_eq!(result["C:"], [2000.0, 50.0]);
    }

    #[test]
    fn something_new_starts_at_zero() {
        let mut rates = Rates::default();
        rates.update(totals(&[("C:", [1000, 500])]), 1.0);
        let result = rates.update(totals(&[("C:", [1000, 500]), ("E:", [9_000_000, 7])]), 1.0);
        assert_eq!(result["E:"], [0.0, 0.0]);
    }

    #[test]
    fn something_that_returns_starts_at_zero() {
        let mut rates = Rates::default();
        rates.update(totals(&[("E:", [1000, 0])]), 1.0);
        rates.update(totals(&[]), 1.0);
        let result = rates.update(totals(&[("E:", [9000, 0])]), 1.0);
        assert_eq!(result["E:"], [0.0, 0.0]);
    }

    #[test]
    fn a_reset_counter_is_not_negative() {
        let mut rates = Rates::default();
        rates.update(totals(&[("WLAN", [9000, 9000])]), 1.0);
        let result = rates.update(totals(&[("WLAN", [10, 9100])]), 1.0);
        assert_eq!(result["WLAN"], [0.0, 100.0]);
    }

    #[test]
    fn no_elapsed_time_gives_no_rate() {
        let mut rates = Rates::default();
        rates.update(totals(&[("C:", [0, 0])]), 0.0);
        let result = rates.update(totals(&[("C:", [1000, 1000])]), 0.0);
        assert_eq!(result["C:"], [0.0, 0.0]);
    }

    #[test]
    fn names_are_shown_like_in_windows() {
        assert_eq!(mount_name("C:\\"), "C:");
        assert_eq!(mount_name("D:\\Data\\"), "D:\\Data");
        let mac = MacAddr([0x00, 0x00, 0x5e, 0x00, 0x53, 0x17]);
        assert_eq!(mac_text(mac), "00-00-5E-00-53-17");
    }
}
