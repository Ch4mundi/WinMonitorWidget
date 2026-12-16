//! The size of the window: as high as its content, but not higher than the space on the screen.

use std::ops::Range;

use dioxus::desktop::tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    platform::windows::MonitorHandleExtWindows,
    window::Window,
};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};

/// Fits the window to the height of its content, given in CSS pixels. If it would then reach
/// below the taskbar, it moves up. Does nothing while the height is right, so a window that
/// was placed partly outside the screen stays there.
pub fn fit_height(window: &Window, content: f64) {
    if window.is_minimized() {
        return;
    }
    let (Some(work_area), Ok(outer), Ok(inner)) = (
        work_area(window),
        window.outer_position(),
        window.inner_position(),
    ) else {
        return;
    };
    let size = window.inner_size();
    // Rounded up: a missing fraction of a pixel would bring back the scrollbar
    let content = (content * window.scale_factor()).ceil() as i32;
    let (top, height) = fit(inner.y, content, work_area);
    if height == size.height as i32 {
        return;
    }
    if top != inner.y {
        // Windows adds an invisible frame for the shadow, so inner and outer position differ
        let y = outer.y + top - inner.y;
        window.set_outer_position(PhysicalPosition::new(outer.x, y));
    }
    window.set_inner_size(PhysicalSize::new(size.width, height as u32));
}

/// The new top and height of a window at `top`.
fn fit(top: i32, content: i32, work_area: Range<i32>) -> (i32, i32) {
    let height = content.min(work_area.end - work_area.start);
    let lowest = work_area.end - height;
    (top.min(lowest), height)
}

/// Top and bottom of the monitor the window is on, without the taskbar.
fn work_area(window: &Window) -> Option<Range<i32>> {
    let monitor = window.current_monitor()?.hmonitor();
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` has its size set and outlives the call. If the monitor was just removed,
    // the call only fails.
    unsafe { GetMonitorInfoW(HMONITOR(monitor as *mut _), &mut info) }
        .as_bool()
        .then_some(info.rcWork.top..info.rcWork.bottom)
}

#[cfg(test)]
mod tests {
    use super::*;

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
