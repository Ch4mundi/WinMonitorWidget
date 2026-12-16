//! The window content: the header and one card per kind of hardware.
//!
//! The disk and network cards still show fixed example values.

use std::collections::BTreeMap;

use dioxus::desktop::use_window;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::format::{bytes, bytes_of, clock, hardware_name, percent};
use crate::metrics::{MemoryModule, MemoryModules};
use crate::state::{Monitor, Samples};
use crate::widgets::{CoreBars, Gauge, HISTORY_LENGTH, History, Meter, Sparkline};

const CSS: &str = include_str!("../assets/style.css");

/// Integrated GPUs reserve less than this (128 MB on Intel) as memory of their own.
const DEDICATED_GPU_MEMORY: u64 = 512 * 1024 * 1024;

/// The root component.
#[component]
pub fn App() -> Element {
    // The cards fetch it with use_context
    let monitor = use_context_provider(Monitor::new);
    let samples = use_context::<Samples>();
    use_future(move || monitor.follow(samples.clone()));

    rsx! {
        style { "{CSS}" }
        div { class: "app",
            Header {}
            main { class: "grid",
                CpuCard {}
                MemoryCard {}
                GpuCards {}
                DiskCard {}
                NetworkCard {}
            }
        }
    }
}

/// Replaces the title bar: the window is dragged and closed here.
#[component]
fn Header() -> Element {
    let window = use_window();
    let drag_window = window.clone();
    let monitor = use_context::<Monitor>();
    let snapshot = monitor.snapshot.read();
    // A space that takes up the line until the name is known
    let host = snapshot
        .as_ref()
        .map_or("\u{a0}", |snapshot| &snapshot.host);

    rsx! {
        header {
            class: "topbar",
            onmousedown: move |event| {
                // Windows ends a drag when the left button is released, so only that one may start it
                if event.trigger_button() == Some(MouseButton::Primary) {
                    drag_window.drag();
                }
            },
            div { class: "brand",
                div { class: "brand-mark",
                    svg { view_box: "0 0 24 24",
                        path { d: "M3 12.5h4l2.5-7 5 13 2.5-6h4" }
                    }
                }
                div {
                    h1 { "Monitor" }
                    p { class: "muted", "{host}" }
                }
            }
            button {
                class: "ghost icon",
                title: "Close",
                aria_label: "Close",
                // Otherwise the drag of the header swallows the click
                onmousedown: move |event| event.stop_propagation(),
                onclick: move |_| window.close(),
                svg { view_box: "0 0 24 24",
                    path { d: "M6 6l12 12M18 6L6 18" }
                }
            }
        }
    }
}

#[component]
fn CpuCard() -> Element {
    let monitor = use_context::<Monitor>();
    let snapshot = monitor.snapshot.read();
    let Some((snapshot, cpu)) = snapshot.as_ref().and_then(|s| Some((s, s.cpu.as_ref()?))) else {
        return rsx! {};
    };
    let load = if snapshot.complete {
        percent(cpu.total)
    } else {
        "–".to_string()
    };
    // Either of them can be unknown
    let cores = cpu.physical_cores.map(|cores| format!("{cores} cores"));
    let base_clock = (cpu.base_mhz > 0).then(|| format!("{} base clock", clock(cpu.base_mhz)));
    let facts: Vec<String> = cores.into_iter().chain(base_clock).collect();

    rsx! {
        section { class: "card cpu",
            div { class: "card-head",
                h2 { "CPU" }
                span { class: "badge", "{cpu.logical.len()} threads" }
            }
            div { class: "card-body split",
                Gauge { fraction: cpu.total, value: load, unit: "%" }
                div { class: "details",
                    strong { {hardware_name(&cpu.brand)} }
                    p { class: "muted", {facts.join(" · ")} }
                    CoreBars { values: cpu.logical.clone() }
                }
            }
            Sparkline { series: vec![monitor.cpu.cloned()], high: 1.0 }
        }
    }
}

#[component]
fn MemoryCard() -> Element {
    let monitor = use_context::<Monitor>();
    let snapshot = monitor.snapshot.read();
    let Some((snapshot, memory)) = snapshot
        .as_ref()
        .and_then(|s| Some((s, s.memory.as_ref()?)))
    else {
        return rsx! {};
    };
    let used = memory.used as f64 / memory.total as f64;
    // Missing until the second sample, or if Windows does not know them
    let modules = snapshot
        .memory_modules
        .as_ref()
        .filter(|memory| !memory.modules.is_empty());

    rsx! {
        section { class: "card ram",
            div { class: "card-head",
                h2 { "Memory" }
                if let Some(kind) = modules.and_then(memory_kind) {
                    span { class: "badge", "{kind}" }
                }
            }
            div { class: "card-body split",
                Gauge { fraction: used, value: percent(used), unit: "%" }
                div { class: "details",
                    strong { "{bytes_of(memory.used, memory.total)} used" }
                    p { class: "muted", "{bytes(memory.available)} available" }
                    if let Some(modules) = modules {
                        p { class: "muted", title: module_names(modules), {module_sizes(modules)} }
                    }
                    // Windows can run without one
                    if memory.swap_total > 0 {
                        Meter {
                            fraction: memory.swap_used as f64 / memory.swap_total as f64,
                            label: "Page file",
                            detail: bytes_of(memory.swap_used, memory.swap_total),
                        }
                    }
                }
            }
            Sparkline { series: vec![monitor.ram.cloned()], high: 1.0 }
        }
    }
}

/// One card per GPU. Only the first has a chart: a laptop with two would need too much height.
#[component]
fn GpuCards() -> Element {
    let monitor = use_context::<Monitor>();
    let snapshot = monitor.snapshot.read();
    let gpus = snapshot.iter().flat_map(|snapshot| &snapshot.gpus);

    rsx! {
        for (index, gpu) in gpus.enumerate() {
            section { key: "{index}", class: "card gpu",
                div { class: "card-head",
                    h2 { "GPU" }
                    span { class: "badge",
                        if gpu.dedicated_total < DEDICATED_GPU_MEMORY {
                            "Integrated"
                        } else {
                            {bytes(gpu.dedicated_total)}
                        }
                    }
                }
                div { class: "card-body split",
                    Gauge {
                        fraction: gpu.load.unwrap_or(0.0),
                        value: gpu.load.map_or("–".to_string(), percent),
                        unit: "%",
                    }
                    div { class: "details",
                        strong { {hardware_name(&gpu.name)} }
                        // An integrated GPU hardly uses its own, so the bar would always be empty
                        if gpu.dedicated_total >= DEDICATED_GPU_MEMORY {
                            Meter {
                                fraction: gpu.dedicated_used as f64 / gpu.dedicated_total as f64,
                                label: "Dedicated memory",
                                detail: bytes_of(gpu.dedicated_used, gpu.dedicated_total),
                            }
                        }
                        Meter {
                            fraction: gpu.shared_used as f64 / gpu.shared_total as f64,
                            label: "Shared memory",
                            detail: bytes_of(gpu.shared_used, gpu.shared_total),
                        }
                    }
                }
                if index == 0 {
                    Sparkline { series: vec![monitor.gpu.cloned()], high: 1.0 }
                }
            }
        }
    }
}

#[component]
fn DiskCard() -> Element {
    rsx! {
        section { class: "card disk",
            div { class: "card-head",
                h2 { "Disk" }
                span { class: "badge ok", "Healthy" }
            }
            div { class: "card-body",
                Meter { fraction: 246.0 / 475.0, label: "C: System", detail: "246 of 475 GB used" }
                p { class: "muted", "UMIS RPETJ512MGE2QDQ · NVMe SSD · NTFS" }
                div { class: "rates",
                    span { class: "rate", "Read " strong { "12.4 MB/s" } }
                    span { class: "rate second", "Write " strong { "3.1 MB/s" } }
                }
            }
            Sparkline {
                series: vec![example_history(11.0, 9.0), example_history(3.5, 5.0)],
                high: 22.0,
            }
        }
    }
}

#[component]
fn NetworkCard() -> Element {
    rsx! {
        section { class: "card net",
            div { class: "card-head",
                h2 { "Network" }
                span { class: "badge ok", "Connected" }
            }
            div { class: "card-body",
                div { class: "row",
                    strong { "WLAN" }
                    span { class: "muted", "325 Mbit/s" }
                }
                p { class: "muted", "Intel Wi-Fi 6 AX201" }
                // Address ranges reserved for documentation
                p { class: "muted", "192.0.2.17 · 00-00-5E-00-53-17" }
                div { class: "rates",
                    span { class: "rate", "Down " strong { "1.8 MB/s" } }
                    span { class: "rate second", "Up " strong { "140 KB/s" } }
                }
                div { class: "row muted",
                    span { "Ethernet" }
                    span { "Disconnected" }
                }
            }
            Sparkline {
                series: vec![example_history(1.6, 1.5), example_history(0.3, 0.4)],
                high: 3.2,
            }
        }
    }
}

/// "DDR4-3200". Modules of different speed all run at that of the slowest.
fn memory_kind(memory: &MemoryModules) -> Option<String> {
    let kind = memory.modules.first()?.kind?;
    let speed = memory
        .modules
        .iter()
        .filter_map(|module| module.speed)
        .min();
    Some(speed.map_or(kind.to_string(), |speed| format!("{kind}-{speed}")))
}

/// "2 × 16 GB · 2 of 2 slots", or "1 × 16 GB + 1 × 8 GB · 2 of 4 slots".
fn module_sizes(memory: &MemoryModules) -> String {
    let mut counts = BTreeMap::new();
    for module in &memory.modules {
        *counts.entry(module.capacity).or_insert(0) += 1;
    }
    // The largest first
    let sizes: Vec<String> = counts
        .iter()
        .rev()
        .map(|(capacity, count)| format!("{count} × {}", module_size(*capacity)))
        .collect();
    let sizes = sizes.join(" + ");
    match memory.slots {
        0 => sizes,
        slots => format!("{sizes} · {} of {slots} slots", memory.modules.len()),
    }
}

/// One line per module for the tooltip: "16 GB Samsung M471A2G43AB2-CWE".
fn module_names(memory: &MemoryModules) -> String {
    let name = |module: &MemoryModule| {
        let size = module_size(module.capacity);
        let name = format!("{size} {} {}", module.manufacturer, module.part_number);
        name.trim_end().to_string()
    };
    memory
        .modules
        .iter()
        .map(name)
        .collect::<Vec<_>>()
        .join("\n")
}

/// "16 GB": modules have whole sizes, so without the decimal of `bytes`.
fn module_size(capacity: u64) -> String {
    bytes(capacity).replace(".0 ", " ")
}

/// Two minutes of invented samples: a wave around `center`.
fn example_history(center: f64, swing: f64) -> History {
    (0..HISTORY_LENGTH)
        .map(|second| {
            let time = second as f64;
            let wave = (time / 11.0).sin() * 0.6 + (time / 2.9 + center).sin() * 0.4;
            (center + swing * wave).max(0.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1024 * 1024 * 1024;

    fn module(capacity: u64, speed: Option<u32>) -> MemoryModule {
        MemoryModule {
            capacity,
            kind: Some("DDR4"),
            speed,
            manufacturer: "Samsung".to_string(),
            part_number: "M471A2G43AB2-CWE".to_string(),
        }
    }

    #[test]
    fn equal_modules_are_counted() {
        let memory = MemoryModules {
            modules: vec![module(16 * GB, Some(3200)), module(16 * GB, Some(3200))],
            slots: 2,
        };
        assert_eq!(module_sizes(&memory), "2 × 16 GB · 2 of 2 slots");
        assert_eq!(memory_kind(&memory).as_deref(), Some("DDR4-3200"));
        assert_eq!(
            module_names(&memory),
            "16 GB Samsung M471A2G43AB2-CWE\n16 GB Samsung M471A2G43AB2-CWE"
        );
    }

    #[test]
    fn different_modules_are_listed() {
        let memory = MemoryModules {
            modules: vec![
                module(8 * GB, Some(2666)),
                module(16 * GB, Some(3200)),
                module(8 * GB, Some(2666)),
            ],
            slots: 4,
        };
        let sizes = "1 × 16 GB + 2 × 8 GB · 3 of 4 slots";
        assert_eq!(module_sizes(&memory), sizes);
        assert_eq!(memory_kind(&memory).as_deref(), Some("DDR4-2666"));
    }

    #[test]
    fn unknown_details_are_left_out() {
        let unknown = MemoryModule {
            kind: None,
            manufacturer: String::new(),
            part_number: String::new(),
            ..module(16 * GB, None)
        };
        let memory = MemoryModules {
            modules: vec![unknown],
            slots: 0,
        };
        assert_eq!(module_sizes(&memory), "1 × 16 GB");
        assert_eq!(module_names(&memory), "16 GB");
        assert_eq!(memory_kind(&memory), None);

        let without_speed = MemoryModules {
            modules: vec![module(16 * GB, None)],
            slots: 1,
        };
        assert_eq!(memory_kind(&without_speed).as_deref(), Some("DDR4"));
    }
}
