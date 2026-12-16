//! The building blocks of the cards: gauge, sparkline, meter and CPU bars.
//!
//! They only draw what they are given and know nothing about where it comes from.
//! Fractions are 0.0 to 1.0. The colors come from the color class of the card
//! around them (`--c` and `--c2` in style.css).

use std::collections::VecDeque;

use dioxus::prelude::*;

use crate::format::percent;

/// Samples in a sparkline: two minutes at one per second.
pub const HISTORY_LENGTH: usize = 120;

/// The values of a sparkline, the newest at the back.
pub type History = VecDeque<f64>;

/// Above this load a CPU bar turns red.
const HIGH_LOAD: f64 = 0.85;

/// A 270° dial; `fraction` fills the arc.
#[component]
pub fn Gauge(fraction: f64, value: String, unit: String) -> Element {
    const RADIUS: f64 = 84.0;
    let circumference = 2.0 * std::f64::consts::PI * RADIUS;
    let arc = circumference * 0.75;
    let filled = arc * limit(fraction);

    rsx! {
        // The dial is open at the bottom, so the view box ends there and saves height
        svg { class: "gauge", view_box: "0 0 200 172",
            // The arc starts at 135° (bottom left) and runs clockwise
            circle {
                class: "gauge-track",
                cx: "100",
                cy: "100",
                r: "{RADIUS}",
                transform: "rotate(135 100 100)",
                style: "stroke-dasharray: {arc} {circumference}",
            }
            circle {
                class: "gauge-fill",
                cx: "100",
                cy: "100",
                r: "{RADIUS}",
                transform: "rotate(135 100 100)",
                style: "stroke-dasharray: {filled} {circumference}",
            }
            text { class: "gauge-value", x: "100", y: "112", "{value}" }
            text { class: "gauge-unit", x: "100", y: "140", "{unit}" }
        }
    }
}

/// The last two minutes of one or two values as a line chart from 0 to `high`.
/// A second series is drawn without an area, so it does not hide the first. `scale` is `high`
/// as text, for charts where it changes.
#[component]
pub fn Sparkline(series: Vec<History>, high: f64, scale: Option<String>) -> Element {
    const WIDTH: f64 = 400.0;
    const HEIGHT: f64 = 36.0;
    let lines: Vec<(String, f64)> = series
        .iter()
        .map(|values| {
            // New samples appear at the right edge; the line grows to the left
            let offset = HISTORY_LENGTH.saturating_sub(values.len());
            let x = |index: usize| (offset + index) as f64 / (HISTORY_LENGTH - 1) as f64 * WIDTH;
            let points: Vec<String> = values
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    let y = HEIGHT - 2.0 - limit(value / high) * (HEIGHT - 4.0);
                    format!("{:.1},{y:.1}", x(index))
                })
                .collect();
            (points.join(" "), x(0))
        })
        .collect();

    rsx! {
        div { class: "chart",
            svg { view_box: "0 0 {WIDTH} {HEIGHT}", preserve_aspect_ratio: "none",
                for (index, (line, first_x)) in lines.iter().enumerate() {
                    if index == 0 {
                        polygon {
                            class: "chart-area",
                            points: "{first_x:.1},{HEIGHT} {line} {WIDTH},{HEIGHT}",
                        }
                    }
                    polyline {
                        class: if index == 0 { "chart-line" } else { "chart-line second" },
                        points: "{line}",
                    }
                }
            }
            span { class: "chart-label",
                "last 2 min"
                if let Some(scale) = scale {
                    " · up to {scale}"
                }
            }
        }
    }
}

/// A horizontal bar with its name on the left and the amounts on the right. `high` turns it red.
#[component]
pub fn Meter(
    fraction: f64,
    label: String,
    detail: String,
    #[props(default)] high: bool,
) -> Element {
    let percent = limit(fraction) * 100.0;
    rsx! {
        div { class: "progress",
            div { class: "progress-text",
                span { class: "progress-label", "{label}" }
                span { "{detail}" }
            }
            div { class: "progress-track",
                div {
                    class: if high { "progress-bar high" } else { "progress-bar" },
                    style: "width: {percent:.1}%",
                }
            }
        }
    }
}

/// One vertical bar per logical CPU, numbered from 0 like in Task Manager.
#[component]
pub fn CoreBars(values: Vec<f64>) -> Element {
    // Narrower bars would not leave room for a two-digit number
    const MAX_PER_ROW: usize = 16;
    // Rows of equal length: 24 CPUs become 12 + 12, not 16 + 8
    let rows = values.len().div_ceil(MAX_PER_ROW).max(1);
    let columns = values.len().div_ceil(rows).max(1);

    rsx! {
        div { class: "cores", style: "--rows: {rows}; --columns: {columns}",
            for (index, value) in values.into_iter().enumerate() {
                div { key: "{index}", class: "core", title: "CPU {index}: {percent(value)} %",
                    div { class: "core-track",
                        div {
                            class: if value > HIGH_LOAD { "core-bar high" } else { "core-bar" },
                            style: "height: {limit(value) * 100.0:.1}%",
                        }
                    }
                    span { "{index}" }
                }
            }
        }
    }
}

/// Keeps a fraction between 0 and 1. 0/0 counts as 0: "NaN" in a style would be ignored, and
/// an ignored dash pattern draws a full gauge.
fn limit(fraction: f64) -> f64 {
    if fraction.is_nan() {
        0.0
    } else {
        fraction.clamp(0.0, 1.0)
    }
}
