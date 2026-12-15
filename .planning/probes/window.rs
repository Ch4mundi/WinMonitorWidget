#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use dioxus::desktop::{Config, LogicalPosition, LogicalSize, WindowBuilder, WindowCloseBehaviour, WindowEvent,
    tao::{event::Event, platform::windows::{WindowBuilderExtWindows, WindowExtWindows}},
    trayicon::{self, menu::{Menu, MenuItem}}, use_tray_menu_event_handler, use_window, use_wry_event_handler};
use dioxus::prelude::*;
fn main() {
    let window = WindowBuilder::new().with_title("MonitorWidget").with_decorations(false).with_resizable(false)
        .with_always_on_top(false).with_position(LogicalPosition::new(100.0, 100.0))
        .with_inner_size(LogicalSize::new(420.0, 900.0)).with_skip_taskbar(true).with_undecorated_shadow(true);
    dioxus::LaunchBuilder::desktop().with_cfg(Config::new().with_window(window).with_menu(None)
        .with_background_color((13, 17, 23, 255)).with_disable_context_menu(true)
        .with_close_behaviour(WindowCloseBehaviour::WindowHides)).launch(App);
}
#[component]
fn App() -> Element {
    let window = use_window();
    use_hook(|| {
        let menu = Menu::new();
        menu.append_items(&[&MenuItem::with_id("toggle", "Show/Hide", true, None), &MenuItem::with_id("quit", "Quit", true, None)]).unwrap();
        trayicon::init_tray_icon(menu, None);
    });
    let w = window.clone();
    use_tray_menu_event_handler(move |event| match event.id().0.as_str() {
        "toggle" => w.set_visible(!w.is_visible()),
        "quit" => { w.set_close_behavior(WindowCloseBehaviour::WindowCloses); w.close(); }
        _ => {}
    });
    use_wry_event_handler(move |event, _| if let Event::WindowEvent { event: WindowEvent::Moved(p), .. } = event { println!("{p:?}"); });
    let (d, p) = (window.clone(), window.clone());
    let _ = window.set_skip_taskbar(true);
    rsx! { header { onmousedown: move |_| d.drag(), button { onmousedown: move |e| e.stop_propagation(), onclick: move |_| p.set_always_on_top(!p.is_always_on_top()), "pin" } } }
}
