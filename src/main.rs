//! WinMonitorWidget: a frameless desktop widget that shows what the PC is doing.
//!
//! `ui.rs` holds the cards, `widgets.rs` the gauges and charts they are made of,
//! `assets/style.css` the look. `window.rs` places the window, `settings.rs` remembers where,
//! `tray.rs` is the icon in the notification area, `instance.rs` prevents a second widget.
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
mod instance;
mod metrics;
mod settings;
mod state;
mod tray;
mod ui;
mod widgets;
mod window;

use dioxus::desktop::{
    Config, LogicalPosition, LogicalSize, WindowBuilder, icon_from_memory,
    tao::platform::windows::WindowBuilderExtWindows, wry,
};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
use windows::core::w;

const ICON: &[u8] = include_bytes!("../assets/icon.png");

fn main() {
    match std::env::args().nth(1).as_deref() {
        None => open_window(),
        Some("--dump") => dump::run(),
        Some(other) => {
            eprintln!("Unknown option {other}\n\nUsage: WinMonitorWidget [--dump]");
            std::process::exit(2);
        }
    }
}

fn open_window() {
    let Some(show_requests) = instance::claim() else {
        eprintln!("WinMonitorWidget is already running");
        return;
    };
    if wry::webview_version().is_err() {
        // Without this check the program would just end, and a release build has no console.
        // SAFETY: both texts are null-terminated literals.
        unsafe {
            MessageBoxW(
                None,
                w!(
                    "WinMonitorWidget needs the Microsoft Edge WebView2 Runtime.\n\nPlease install it from Microsoft and start WinMonitorWidget again."
                ),
                w!("WinMonitorWidget"),
                MB_ICONERROR,
            );
        }
        std::process::exit(1);
    }
    // Before the window, so that values are there when its page has loaded
    let samples = state::start_sampler();
    let settings = settings::Settings::load();

    // Debug builds of Dioxus restore the last size and position unless both are set here. The
    // size is that of the first moment, and `place` moves the window before it becomes visible.
    let window = WindowBuilder::new()
        .with_title("WinMonitorWidget")
        .with_window_icon(icon_from_memory(ICON).ok())
        .with_inner_size(LogicalSize::new(420.0, 960.0))
        .with_position(LogicalPosition::new(0.0, 0.0))
        .with_always_on_top(settings.always_on_top)
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_resizable(false)
        .with_skip_taskbar(true);
    dioxus::LaunchBuilder::desktop()
        .with_context(samples)
        .with_context(settings)
        .with_context(show_requests)
        .with_cfg(
            Config::new()
                .with_window(window)
                .with_on_window(move |window, _| window::place(&window, settings.position))
                .with_menu(None)
                // `tray.rs` does it, so that the rest of the program hears about it
                .with_tray_icon_show_window_on_click(false)
                // The page background, so the window is not white while it loads
                .with_background_color((13, 17, 23, 255))
                .with_disable_context_menu(true),
        )
        .launch(ui::App);
}
