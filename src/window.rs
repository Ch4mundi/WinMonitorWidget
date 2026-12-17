//! The window on the screen: where it opens, how high it is, and whether it stays on top.

use std::ops::Range;

use dioxus::desktop::tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    monitor::MonitorHandle,
    platform::windows::{MonitorHandleExtWindows, WindowExtWindows},
    window::Window,
};
use dioxus::desktop::{DesktopContext, WindowCloseBehaviour};
use dioxus::prelude::*;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};

use crate::settings::{Position, Settings};

/// Space between the widget and the screen edges when it opens for the first time.
const MARGIN: i32 = 12;

/// The least part of the header that must be on a screen: without a taskbar button, the header
/// is the only way to get hold of the window.
const REACHABLE_WIDTH: i32 = 100;
const REACHABLE_HEIGHT: i32 = 24;
const HEADER_HEIGHT: i32 = 54;

/// The window together with its state and settings. Everything that changes them goes through
/// here, so the window, the header, the tray menu and the file always agree.
#[derive(Clone)]
pub struct WidgetWindow {
    window: DesktopContext,
    settings: Signal<Settings>,
    visible: Signal<bool>,
    in_tray: Signal<bool>,
}

impl WidgetWindow {
    /// Must be called inside a component, which then owns the signals.
    pub fn new(window: DesktopContext, settings: Settings) -> Self {
        Self {
            window,
            settings: Signal::new(settings),
            visible: Signal::new(true),
            in_tray: Signal::new(false),
        }
    }

    pub fn always_on_top(&self) -> bool {
        self.settings.read().always_on_top
    }

    /// False while the widget is only in the tray.
    pub fn visible(&self) -> bool {
        (self.visible)()
    }

    /// Whether there is a tray icon that can bring a hidden window back.
    pub fn in_tray(&self) -> bool {
        (self.in_tray)()
    }

    /// From now on, closing the window only hides it.
    pub fn stay_in_tray(&mut self) {
        self.window
            .set_close_behavior(WindowCloseBehaviour::WindowHides);
        self.in_tray.set(true);
    }

    pub fn set_always_on_top(&mut self, on: bool) {
        self.window.set_always_on_top(on);
        self.settings.write().always_on_top = on;
        self.settings.peek().save();
    }

    /// Saves where the window is, if it was moved since the last time.
    pub fn remember_position(&mut self) {
        // Windows moves a minimized window far off the screen
        if self.window.is_minimized() || !self.window.is_visible() {
            return;
        }
        let Ok(corner) = self.window.inner_position() else {
            return;
        };
        let position = Some(Position {
            x: corner.x,
            y: corner.y,
        });
        if self.settings.peek().position != position {
            self.settings.write().position = position;
            self.settings.peek().save();
        }
    }

    /// Fits the window to the height of its content, given in CSS pixels. If it would then
    /// reach below the taskbar, it moves up. Does nothing while the height is right, so a
    /// window that was placed partly outside the screen stays there.
    pub fn fit_height(&self, content: f64) {
        let window = &self.window;
        if window.is_minimized() {
            return;
        }
        let area = window.current_monitor().as_ref().and_then(work_area);
        let (Some(area), Ok(corner)) = (area, window.inner_position()) else {
            return;
        };
        let size = window.inner_size();
        // Rounded up: a missing fraction of a pixel would bring back the scrollbar
        let content = (content * window.scale_factor()).ceil() as i32;
        let (top, height) = fit(corner.y, content, area.top..area.bottom);
        if height == size.height as i32 {
            return;
        }
        move_to(
            window,
            Position {
                x: corner.x,
                y: top,
            },
        );
        window.set_inner_size(PhysicalSize::new(size.width, height as u32));
    }

    pub fn drag(&self) {
        self.window.drag();
    }

    /// Hides the window, or ends the program if nothing could bring the window back.
    pub fn hide(&mut self) {
        if !*self.in_tray.peek() {
            return self.quit();
        }
        self.remember_position();
        self.window.set_visible(false);
        self.visible.set(false);
    }

    /// Shows the window in front of the others, also if it was only covered or minimized.
    pub fn show(&mut self) {
        if !*self.visible.peek() {
            // Its monitor may be gone by now
            place(&self.window, self.settings.peek().position);
        }
        self.window.set_visible(true);
        self.window.set_minimized(false);
        // Windows adds a taskbar button when it shows a window
        let _ = self.window.set_skip_taskbar(true);
        self.window.set_focus();
        self.visible.set(true);
    }

    pub fn quit(&mut self) {
        self.remember_position();
        self.window
            .set_close_behavior(WindowCloseBehaviour::WindowCloses);
        self.window.close();
    }
}

/// Puts a new window where it was the last time, or at the top right of the primary monitor.
///
/// The position for the `WindowBuilder` is not enough: tao ignores it if the corner of the
/// window is on no monitor, and that corner includes an invisible frame. This would already
/// happen to a window at the top edge of the screen.
pub fn place(window: &Window, saved: Option<Position>) {
    let Some(primary) = window.primary_monitor().as_ref().and_then(work_area) else {
        return;
    };
    let areas: Vec<RECT> = window
        .available_monitors()
        .filter_map(|monitor| work_area(&monitor))
        .collect();
    let width = window.inner_size().width as i32;
    move_to(window, start_position(saved, width, &areas, primary));
}

/// The saved position, unless the header would be out of reach, e.g. because a monitor was
/// removed.
fn start_position(saved: Option<Position>, width: i32, areas: &[RECT], primary: RECT) -> Position {
    let overlap =
        |from: i32, length: i32, start: i32, end: i32| (from + length).min(end) - from.max(start);
    let reachable = |position: &Position| {
        areas.iter().any(|area| {
            overlap(position.x, width, area.left, area.right) >= REACHABLE_WIDTH
                && overlap(position.y, HEADER_HEIGHT, area.top, area.bottom) >= REACHABLE_HEIGHT
        })
    };
    saved.filter(reachable).unwrap_or(Position {
        x: primary.right - MARGIN - width,
        y: primary.top + MARGIN,
    })
}

/// Moves the visible part of the window to `position`.
fn move_to(window: &Window, position: Position) {
    let (Ok(outer), Ok(inner)) = (window.outer_position(), window.inner_position()) else {
        return;
    };
    if (inner.x, inner.y) == (position.x, position.y) {
        return;
    }
    // Windows adds an invisible frame for the shadow, so inner and outer position differ
    window.set_outer_position(PhysicalPosition::new(
        outer.x + position.x - inner.x,
        outer.y + position.y - inner.y,
    ));
}

/// The new top and height of a window at `top`.
fn fit(top: i32, content: i32, work_area: Range<i32>) -> (i32, i32) {
    let height = content.min(work_area.end - work_area.start);
    let lowest = work_area.end - height;
    (top.min(lowest), height)
}

/// The space on a monitor without the taskbar.
fn work_area(monitor: &MonitorHandle) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` has its size set and outlives the call. If the monitor was just removed,
    // the call only fails.
    unsafe { GetMonitorInfoW(HMONITOR(monitor.hmonitor() as *mut _), &mut info) }
        .as_bool()
        .then_some(info.rcWork)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRIMARY: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1032,
    };
    const LEFT: RECT = RECT {
        left: -2560,
        top: -200,
        right: 0,
        bottom: 1192,
    };
    const DEFAULT: (i32, i32) = (1488, 12);

    /// Where a 420 px wide window opens that was closed at `x`, `y`.
    fn opens_at(x: i32, y: i32, areas: &[RECT]) -> (i32, i32) {
        let position = start_position(Some(Position { x, y }), 420, areas, PRIMARY);
        (position.x, position.y)
    }

    #[test]
    fn the_first_start_is_at_the_top_right() {
        let position = start_position(None, 420, &[PRIMARY], PRIMARY);
        assert_eq!((position.x, position.y), DEFAULT);
    }

    #[test]
    fn a_window_opens_where_it_was() {
        assert_eq!(opens_at(48, 9, &[PRIMARY]), (48, 9));
        assert_eq!(opens_at(0, 0, &[PRIMARY]), (0, 0));
        // Partly outside, as the user left it
        assert_eq!(opens_at(-300, -20, &[PRIMARY]), (-300, -20));
        assert_eq!(opens_at(1800, 900, &[PRIMARY]), (1800, 900));
    }

    #[test]
    fn a_monitor_on_the_left_has_negative_coordinates() {
        assert_eq!(opens_at(-2548, -188, &[PRIMARY, LEFT]), (-2548, -188));
    }

    #[test]
    fn a_window_on_a_removed_monitor_returns() {
        assert_eq!(opens_at(-2548, -188, &[PRIMARY]), DEFAULT);
        assert_eq!(opens_at(2400, 12, &[PRIMARY]), DEFAULT);
    }

    #[test]
    fn a_window_whose_header_is_out_of_reach_returns() {
        // 99 px on the right
        assert_eq!(opens_at(1821, 12, &[PRIMARY]), DEFAULT);
        // Header above the screen, or behind the taskbar
        assert_eq!(opens_at(700, -40, &[PRIMARY]), DEFAULT);
        assert_eq!(opens_at(700, 1020, &[PRIMARY]), DEFAULT);
    }

    #[test]
    fn a_window_with_enough_space_stays_where_it_is() {
        assert_eq!(fit(37, 900, 0..1032), (37, 900));
        assert_eq!(fit(132, 900, 0..1032), (132, 900));
    }

    #[test]
    fn a_window_moves_up_instead_of_below_the_taskbar() {
        assert_eq!(fit(37, 1010, 0..1032), (22, 1010));
        // Taskbar at the top, or a second monitor further down
        assert_eq!(fit(300, 900, 48..1080), (180, 900));
    }

    #[test]
    fn a_window_is_never_higher_than_the_work_area() {
        assert_eq!(fit(37, 1500, 0..1032), (0, 1032));
        assert_eq!(fit(37, 1500, 48..1080), (37, 1032));
    }

    #[test]
    fn a_window_above_the_screen_stays_there() {
        assert_eq!(fit(-20, 900, 0..1032), (-20, 900));
    }
}
