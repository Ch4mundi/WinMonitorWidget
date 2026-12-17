//! The window content: the header and one card per kind of hardware.
//!
//! What a source cannot deliver is left out of its card, or the whole card is.

use std::collections::BTreeMap;

use dioxus::desktop::tao::event::Event;
use dioxus::desktop::{WindowEvent, use_window, use_wry_event_handler};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::format::{bytes, bytes_of, clock, hardware_name, link_speeds, percent, rate};
use crate::instance::ShowRequests;
use crate::metrics::{Health, MemoryModule, MemoryModules, Volume};
use crate::settings::Settings;
use crate::state::{Monitor, Samples};
use crate::tray::use_tray;
use crate::widgets::{CoreBars, Gauge, History, Meter, Sparkline};
use crate::window::WidgetWindow;

const CSS: &str = include_str!("../assets/style.css");

/// Integrated GPUs reserve less than this (128 MB on Intel) as memory of their own.
const DEDICATED_GPU_MEMORY: u64 = 512 * 1024 * 1024;

/// Above this use, the bar of a drive turns red.
const FULL_DRIVE: f64 = 0.9;

/// The least height of the charts in bytes per second, so that idle noise does not fill them.
const DISK_CHART: f64 = 1024.0 * 1024.0;
const NETWORK_CHART: f64 = 100.0 * 1024.0;

/// The root component.
#[component]
pub fn App() -> Element {
    // The cards fetch it with use_context
    let monitor = use_context_provider(Monitor::new);
    let samples = use_context::<Samples>();
    use_future(move || monitor.follow(samples.clone()));

    let desktop = use_window();
    let settings = use_context::<Settings>();
    let window = use_context_provider(|| WidgetWindow::new(desktop, settings));
    use_tray(&window);
    let mut closing_window = window.clone();
    use_wry_event_handler(move |event, _| {
        // Alt+F4 does not go through the button in the header
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            closing_window.hide();
        }
    });
    let show_requests = use_context::<ShowRequests>();
    let requested_window = window.clone();
    use_future(move || {
        let (requests, mut window) = (show_requests.clone(), requested_window.clone());
        async move {
            loop {
                requests.notified().await;
                window.show();
            }
        }
    });
    let shown_window = window.clone();
    let mut shown_monitor = monitor;
    use_effect(move || shown_monitor.set_live(shown_window.visible()));
    let mut content_height = use_signal(|| None);
    // Not only when the content changes: with every sample, because the window may have been
    // moved, also to another monitor, or the taskbar may have changed
    use_effect(move || {
        monitor.snapshot.read();
        if let Some(height) = content_height() {
            window.fit_height(height);
        }
        window.clone().remember_position();
    });

    rsx! {
        style { "{CSS}" }
        div {
            class: "app",
            onresize: move |event| {
                // The first sample lacks some rows. Waiting for them saves a visible jump.
                let complete = monitor.snapshot.peek().as_ref().is_some_and(|s| s.complete);
                if complete && let Ok(size) = event.get_border_box_size() {
                    content_height.set(Some(size.height));
                }
            },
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

/// Replaces the title bar: the window is dragged, pinned and hidden here.
#[component]
fn Header() -> Element {
    let window = use_context::<WidgetWindow>();
    let on_top = window.always_on_top();
    let hide = if window.in_tray() {
        "Hide (still in the tray)"
    } else {
        "Close"
    };
    let (drag_window, mut pin_window, mut hide_window) = (window.clone(), window.clone(), window);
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
            div {
                class: "actions",
                // Otherwise the drag of the header swallows the clicks
                onmousedown: move |event| event.stop_propagation(),
                button {
                    class: if on_top { "ghost icon on" } else { "ghost icon" },
                    title: if on_top { "Always on top: on" } else { "Always on top: off" },
                    aria_label: "Always on top",
                    aria_pressed: on_top,
                    onclick: move |_| pin_window.set_always_on_top(!on_top),
                    svg { view_box: "0 0 24 24",
                        path { class: "pin-head", d: "M8 3h8l-1.5 7 3.5 3v2H6v-2l3.5-3z" }
                        path { d: "M12 15v6" }
                    }
                }
                button {
                    class: "ghost icon",
                    title: hide,
                    aria_label: hide,
                    onclick: move |_| hide_window.hide(),
                    svg { view_box: "0 0 24 24",
                        path { d: "M6 6l12 12M18 6L6 18" }
                    }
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
            Sparkline { series: vec![monitor.charts.read().cpu.clone()], high: 1.0 }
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
            Sparkline { series: vec![monitor.charts.read().ram.clone()], high: 1.0 }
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
                    Sparkline { series: vec![monitor.charts.read().gpu.clone()], high: 1.0 }
                }
            }
        }
    }
}

#[component]
fn DiskCard() -> Element {
    let monitor = use_context::<Monitor>();
    let snapshot = monitor.snapshot.read();
    let Some(snapshot) = snapshot.as_ref().filter(|s| !s.volumes.is_empty()) else {
        return rsx! {};
    };
    let measured = |value| {
        if snapshot.complete {
            rate(value)
        } else {
            "–".to_string()
        }
    };
    let charts = monitor.charts.read();
    let series = vec![charts.disk_read.clone(), charts.disk_write.clone()];
    let high = highest(&series, DISK_CHART);

    rsx! {
        section { class: "card disk",
            div { class: "card-head",
                h2 { "Disk" }
                match worst_health(&snapshot.volumes) {
                    Some((Health::Healthy, _)) => rsx! { span { class: "badge ok", "Healthy" } },
                    Some((Health::Warning, disk)) => rsx! {
                        span { class: "badge error", title: "{disk}", "Warning" }
                    },
                    Some((Health::Unhealthy, disk)) => rsx! {
                        span { class: "badge error", title: "{disk}", "Unhealthy" }
                    },
                    None => rsx! {},
                }
            }
            div { class: "card-body",
                for volume in &snapshot.volumes {
                    div { key: "{volume.mount}", class: "entry",
                        Meter {
                            fraction: used_part(volume),
                            label: format!("{} {}", volume.mount, volume.label),
                            detail: format!("{} used", bytes_of(used_bytes(volume), volume.total)),
                            high: used_part(volume) > FULL_DRIVE,
                        }
                        p { class: "muted", {drive_details(volume)} }
                        div { class: "rates",
                            span { class: "rate", "Read " strong { {measured(volume.read_per_s)} } }
                            span { class: "rate second", "Write " strong { {measured(volume.write_per_s)} } }
                        }
                    }
                }
            }
            Sparkline { series, high, scale: rate(high) }
        }
    }
}

/// Only with a complete sample: before that, virtual adapters cannot be told from real ones.
#[component]
fn NetworkCard() -> Element {
    let monitor = use_context::<Monitor>();
    let snapshot = monitor.snapshot.read();
    let adapters = match snapshot.as_ref() {
        Some(snapshot) if snapshot.complete && !snapshot.adapters.is_empty() => &snapshot.adapters,
        _ => return rsx! {},
    };
    let connected = adapters.iter().any(|adapter| adapter.connected);
    let charts = monitor.charts.read();
    let series = vec![charts.net_down.clone(), charts.net_up.clone()];
    let high = highest(&series, NETWORK_CHART);

    rsx! {
        section { class: "card net",
            div { class: "card-head",
                h2 { "Network" }
                if connected {
                    span { class: "badge ok", "Connected" }
                } else {
                    span { class: "badge", "Disconnected" }
                }
            }
            div { class: "card-body",
                for adapter in adapters.iter().filter(|adapter| adapter.connected) {
                    div { key: "{adapter.name}", class: "entry",
                        div { class: "row",
                            strong { "{adapter.name}" }
                            if let (Some(down), Some(up)) = (adapter.down_bits, adapter.up_bits) {
                                span { class: "muted", {link_speeds(down, up)} }
                            }
                        }
                        if let Some(description) = &adapter.description {
                            p { class: "muted", {hardware_name(description)} }
                        }
                        p { class: "muted",
                            if let Some(ip) = adapter.ipv4 {
                                "{ip} · {adapter.mac}"
                            } else {
                                "No IPv4 address · {adapter.mac}"
                            }
                        }
                        div { class: "rates",
                            span { class: "rate", "Down " strong { {rate(adapter.down_per_s)} } }
                            span { class: "rate second", "Up " strong { {rate(adapter.up_per_s)} } }
                        }
                    }
                }
                for adapter in adapters.iter().filter(|adapter| !adapter.connected) {
                    div {
                        key: "{adapter.name}",
                        class: "row muted",
                        title: adapter.description.as_deref().map(hardware_name),
                        span { "{adapter.name}" }
                        span { "Disconnected" }
                    }
                }
            }
            Sparkline { series, high, scale: rate(high) }
        }
    }
}

/// The highest value of a chart, but at least `minimum`.
fn highest(series: &[History], minimum: f64) -> f64 {
    series.iter().flatten().copied().fold(minimum, f64::max)
}

fn used_bytes(volume: &Volume) -> u64 {
    volume.total.saturating_sub(volume.available)
}

fn used_part(volume: &Volume) -> f64 {
    used_bytes(volume) as f64 / volume.total as f64
}

/// "UMIS RPETJ512MGE2QDQ · NVMe SSD · NTFS", without what is unknown.
fn drive_details(volume: &Volume) -> String {
    let mut details = Vec::new();
    if let Some(disk) = &volume.disk {
        details.push(disk.model.clone());
        let kind: Vec<&str> = disk.bus.into_iter().chain(disk.media).collect();
        details.push(kind.join(" "));
    }
    details.push(volume.file_system.clone());
    details.retain(|detail| !detail.is_empty());
    details.join(" · ")
}

/// The worst health of all disks, and the model of that disk.
fn worst_health(volumes: &[Volume]) -> Option<(Health, &str)> {
    let disks = volumes.iter().filter_map(|volume| volume.disk.as_ref());
    disks
        .filter_map(|disk| Some((disk.health?, disk.model.as_str())))
        .max_by_key(|(health, _)| *health)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::PhysicalDisk;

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

    fn volume(mount: &str, health: Option<Health>) -> Volume {
        Volume {
            mount: mount.to_string(),
            label: "System".to_string(),
            file_system: "NTFS".to_string(),
            total: 100 * GB,
            available: 25 * GB,
            read_per_s: 0.0,
            write_per_s: 0.0,
            disk: Some(PhysicalDisk {
                model: format!("Disk of {mount}"),
                media: Some("SSD"),
                bus: Some("NVMe"),
                health,
            }),
        }
    }

    #[test]
    fn drive_details_leave_out_what_is_unknown() {
        let mut volume = volume("C:", None);
        assert_eq!(drive_details(&volume), "Disk of C: · NVMe SSD · NTFS");

        let disk = volume.disk.as_mut().unwrap();
        (disk.media, disk.bus) = (None, Some("USB"));
        assert_eq!(drive_details(&volume), "Disk of C: · USB · NTFS");

        volume.disk.as_mut().unwrap().bus = None;
        assert_eq!(drive_details(&volume), "Disk of C: · NTFS");

        volume.disk = None;
        assert_eq!(drive_details(&volume), "NTFS");
    }

    #[test]
    fn the_worst_disk_decides_about_the_badge() {
        let mut volumes = vec![volume("C:", Some(Health::Healthy)), volume("D:", None)];
        let worst = worst_health(&volumes);
        assert_eq!(worst, Some((Health::Healthy, "Disk of C:")));

        volumes.insert(0, volume("B:", Some(Health::Unhealthy)));
        volumes.push(volume("E:", Some(Health::Warning)));
        let worst = worst_health(&volumes);
        assert_eq!(worst, Some((Health::Unhealthy, "Disk of B:")));

        assert_eq!(worst_health(&[volume("C:", None)]), None);
    }

    #[test]
    fn charts_have_a_minimum_height() {
        let series = [History::from([3.0, 8.0]), History::from([5.0])];
        assert_eq!(highest(&series, 1.0), 8.0);
        assert_eq!(highest(&series, 10.0), 10.0);
        assert_eq!(highest(&[], 10.0), 10.0);
    }
}
