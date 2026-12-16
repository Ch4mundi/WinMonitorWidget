//! MonitorWidget: a frameless desktop widget that shows what the PC is doing.
//!
//! `ui.rs` holds the cards, `widgets.rs` the gauges and charts they are made of,
//! `assets/style.css` the look. `window.rs` fits the window to its content.
//! `metrics` collects the values, `state.rs` brings them to the cards, `format.rs` turns them
//! into text.
//!
//! ```text
//! cargo run              # the widget
//! cargo run -- --dump    # print all values once, without a window
//! ```

// A release build is a pure GUI program: no console window. Debug builds keep it for output.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dump;
mod format;
mod metrics;
mod state;
mod ui;
mod widgets;
mod window;

use dioxus::desktop::{
    Config, LogicalPosition, LogicalSize, WindowBuilder,
    tao::platform::windows::WindowBuilderExtWindows,
};

fn main() {
    match std::env::args().nth(1).as_deref() {
        None => open_window(),
        Some("--dump") => dump::run(),
        Some(other) => {
            eprintln!("Unknown option {other}\n\nUsage: MonitorWidget [--dump]");
            std::process::exit(2);
        }
    }
}

fn open_window() {
    // Before the window, so that values are there when its page has loaded
    let samples = state::start_sampler();

    // Debug builds of Dioxus restore the last size and position unless both are set here, and
    // keep the window on top unless they get a WindowBuilder
    let window = WindowBuilder::new()
        .with_title("MonitorWidget")
        .with_inner_size(LogicalSize::new(420.0, 960.0))
        .with_position(LogicalPosition::new(40.0, 36.0))
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_resizable(false)
        .with_skip_taskbar(true);
    dioxus::LaunchBuilder::desktop()
        .with_context(samples)
        .with_cfg(
            Config::new()
                .with_window(window)
                .with_menu(None)
                // The page background, so the window is not white while it loads
                .with_background_color((13, 17, 23, 255))
                .with_disable_context_menu(true),
        )
        .launch(ui::App);
}
