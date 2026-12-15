//! `--dump`: prints every collected value as text, to check the collector without the window.

use std::thread::sleep;
use std::time::Duration;

use crate::format::{bytes, bytes_of, link_speed, percent, rate};
use crate::metrics::{Collector, Snapshot};

/// Samples twice, one second apart, because loads and rates need two samples.
pub fn run() {
    let mut collector = Collector::new();
    collector.sample();
    sleep(Duration::from_secs(1));
    print(&collector.sample());
}

fn print(snapshot: &Snapshot) {
    println!("Host     {}", snapshot.host);
    match &snapshot.cpu {
        Some(cpu) => {
            println!("CPU      {}", cpu.brand);
            let cores = cpu.physical_cores.map_or("?".into(), |n| n.to_string());
            let (threads, mhz) = (cpu.logical.len(), cpu.base_mhz);
            println!("         {cores} cores, {threads} threads, base clock {mhz} MHz");
            println!("         total {} %", percent(cpu.total));
            let loads: Vec<String> = cpu.logical.iter().map(|load| percent(*load)).collect();
            println!("         per logical CPU: {}", loads.join(" "));
        }
        None => println!("CPU      no values"),
    }
    match &snapshot.memory {
        Some(memory) => {
            println!("Memory   {} used", bytes_of(memory.used, memory.total));
            println!("         {} available", bytes(memory.available));
            let page_file = bytes_of(memory.swap_used, memory.swap_total);
            println!("         page file {page_file}");
        }
        None => println!("Memory   no values"),
    }
    if let Some(memory) = &snapshot.memory_modules {
        println!(
            "         {} of {} slots used",
            memory.modules.len(),
            memory.slots
        );
        for module in &memory.modules {
            let kind = module.kind.unwrap_or("unknown type");
            let speed = module.speed.map_or("?".into(), |speed| speed.to_string());
            println!(
                "         {} {kind}-{speed}, {} {}",
                bytes(module.capacity),
                module.manufacturer,
                module.part_number
            );
        }
    }
    for gpu in &snapshot.gpus {
        println!("GPU      {}", gpu.name);
        let load = gpu.load.map_or("?".into(), percent);
        println!("         load {load} %");
        let dedicated = bytes_of(gpu.dedicated_used, gpu.dedicated_total);
        let shared = bytes_of(gpu.shared_used, gpu.shared_total);
        println!("         dedicated {dedicated}, shared {shared}");
    }
    for volume in &snapshot.volumes {
        let used = volume.total.saturating_sub(volume.available);
        println!(
            "Volume   {} {} ({})",
            volume.mount, volume.label, volume.file_system
        );
        println!("         {} used", bytes_of(used, volume.total));
        if let Some(disk) = &volume.disk {
            let (media, bus) = (disk.media.unwrap_or("?"), disk.bus.unwrap_or("?"));
            println!("         {}, {media}, {bus}, {:?}", disk.model, disk.health);
        }
        let (read, write) = (rate(volume.read_per_s), rate(volume.write_per_s));
        println!("         read {read}, write {write}");
    }
    for adapter in &snapshot.adapters {
        let state = if adapter.connected {
            "connected"
        } else {
            "disconnected"
        };
        println!("Network  {}, {state}", adapter.name);
        if let (Some(kind), Some(description)) = (adapter.kind, &adapter.description) {
            println!("         {kind:?}, {description}");
        }
        let ip = adapter.ipv4.map_or("no IPv4".into(), |ip| ip.to_string());
        println!("         {ip}, {}", adapter.mac);
        let speed = |bits: Option<u64>| bits.map_or("?".into(), link_speed);
        let (down, up) = (speed(adapter.down_bits), speed(adapter.up_bits));
        println!("         link {down} down, {up} up");
        let (down, up) = (rate(adapter.down_per_s), rate(adapter.up_per_s));
        println!("         {down} down, {up} up");
    }
}
