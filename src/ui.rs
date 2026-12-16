//! The window content: the header and one card per kind of hardware.
//!
//! The CPU card is live; the other cards still show fixed example values.

use dioxus::desktop::use_window;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::format::{clock, hardware_name, percent};
use crate::state::{Monitor, Samples};
use crate::widgets::{CoreBars, Gauge, HISTORY_LENGTH, History, Meter, Sparkline};

const CSS: &str = include_str!("../assets/style.css");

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
                GpuCard {}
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
    rsx! {
        section { class: "card ram",
            div { class: "card-head",
                h2 { "Memory" }
                span { class: "badge", "DDR4-3200" }
            }
            div { class: "card-body split",
                Gauge { fraction: 11.3 / 31.7, value: "36", unit: "%" }
                div { class: "details",
                    strong { "11.3 of 31.7 GB used" }
                    p { class: "muted", "20.4 GB available" }
                    p { class: "muted", "2 × 16 GB · 2 of 2 slots" }
                    Meter { fraction: 0.4 / 4.8, label: "Page file", detail: "0.4 of 4.8 GB" }
                }
            }
            Sparkline { series: vec![example_history(0.36, 0.04)], high: 1.0 }
        }
    }
}

#[component]
fn GpuCard() -> Element {
    rsx! {
        section { class: "card gpu",
            div { class: "card-head",
                h2 { "GPU" }
                span { class: "badge", "Integrated" }
            }
            div { class: "card-body split",
                Gauge { fraction: 0.14, value: "14", unit: "%" }
                div { class: "details",
                    strong { "Intel UHD Graphics 730" }
                    Meter { fraction: 0.9 / 15.8, label: "Shared memory", detail: "0.9 of 15.8 GB" }
                }
            }
            Sparkline { series: vec![example_history(0.15, 0.14)], high: 1.0 }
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
