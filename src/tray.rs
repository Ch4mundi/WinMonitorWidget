//! The icon in the notification area: the way back to a hidden widget, and the way to end it.

use std::error::Error;

use dioxus::desktop::trayicon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use dioxus::desktop::trayicon::{
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use dioxus::desktop::{icon_from_memory, use_muda_event_handler, use_tray_icon_event_handler};
use dioxus::prelude::*;

use crate::window::WidgetWindow;

/// 32 px: Windows scales it to the 16 to 32 px it needs.
const ICON: &[u8] = include_bytes!("../assets/tray.png");

const TOGGLE: &str = "toggle";
const ON_TOP: &str = "on-top";
const QUIT: &str = "quit";

#[derive(Clone)]
struct Tray {
    /// The icon disappears when this is dropped.
    _icon: TrayIcon,
    toggle: MenuItem,
    on_top: CheckMenuItem,
}

impl Tray {
    fn new() -> Result<Self, Box<dyn Error>> {
        let toggle = MenuItem::with_id(TOGGLE, "Hide", true, None);
        let on_top = CheckMenuItem::with_id(ON_TOP, "Always on top", true, false, None);
        let menu = Menu::with_items(&[
            &toggle,
            &on_top,
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(QUIT, "Quit", true, None),
        ])?;
        let icon = TrayIconBuilder::new()
            .with_icon(icon_from_memory(ICON)?)
            .with_tooltip("WinMonitorWidget")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;
        Ok(Self {
            _icon: icon,
            toggle,
            on_top,
        })
    }
}

/// Adds the tray icon and connects it to the window. From then on, closing the window only
/// hides it. If there is no icon, closing it still ends the program.
pub fn use_tray(window: &WidgetWindow) {
    let mut tray_window = window.clone();
    let tray = use_hook(move || match Tray::new() {
        Ok(tray) => {
            tray_window.stay_in_tray();
            Some(tray)
        }
        Err(error) => {
            eprintln!("No tray icon: {error}");
            None
        }
    });

    // The menu follows the window, also when the header or the keyboard changed it
    let shown_window = window.clone();
    use_effect(move || {
        let visible = shown_window.visible();
        let on_top = shown_window.always_on_top();
        if let Some(tray) = &tray {
            tray.toggle.set_text(if visible { "Hide" } else { "Show" });
            tray.on_top.set_checked(on_top);
        }
    });

    let mut menu_window = window.clone();
    // Not `use_tray_menu_event_handler`, which never hears anything in Dioxus 0.7.10: tray and
    // window menus share one event source, and it only accepts the receiver for window menus,
    // which Dioxus registers first
    use_muda_event_handler(move |event| match event.id().0.as_str() {
        TOGGLE if menu_window.visible() => menu_window.hide(),
        TOGGLE => menu_window.show(),
        ON_TOP => menu_window.set_always_on_top(!menu_window.always_on_top()),
        QUIT => menu_window.quit(),
        _ => {}
    });

    let mut icon_window = window.clone();
    use_tray_icon_event_handler(move |event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            icon_window.show();
        }
    });
}
