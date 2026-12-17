# Phase 3 Plan 2: Tray Icon, Hide and Quit Summary

**The widget lives in the notification area: it hides there instead of closing, stops drawing while hidden, and a second start brings the running widget back**

## Accomplishments
- Tray icon with "Show"/"Hide", "Always on top", "Quit"; a left click shows the widget
- Check mark in the menu and pin in the header always agree
- Header button and Alt+F4 hide the widget; only "Quit" ends it
- Hidden: values are collected, nothing is drawn, and the charts have no gap afterwards
- Only one widget at a time
- Tray behaviour approved by the user. The second start was added after that and is only tested by script.

## Files Created/Modified
- `src/tray.rs` - icon and menu (new)
- `src/instance.rs` - second start (new)
- `src/window.rs` - `WidgetWindow` with `show()`, `hide()`, `quit()`
- `src/state.rs` - `Charts` with all histories; `Monitor` collects without drawing while hidden
- `src/ui.rs`, `src/main.rs` - connect them
- `assets/icon.png` (256 px, window), `assets/tray.png` (32 px) - the brand mark of the header
- `Cargo.toml` - windows features `Win32_Security`, `Win32_System_Threading`

## Decisions Made
- Without a tray icon, the header button ends the program, so the widget cannot get lost
- Dioxus' own handling of the tray click is off: the menu text and the paused drawing would not hear about it
- Showing the widget checks its position again, because its monitor may be gone
- Second start: a named Windows event per signed-in user. If it is not available, a second widget opens rather than none.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Menu entries did nothing**
- **Found during:** Task 1, in the running window
- **Issue:** `use_tray_menu_event_handler` never hears anything in Dioxus 0.7.10. Tray and window menus share one event source that only accepts its first receiver, and Dioxus registers the one for window menus first.
- **Fix:** `use_muda_event_handler`, which gets the tray events as well. To be checked with each Dioxus update.

### Added on request

**2. A second start shows the running widget**
- Asked for by the user at the check: a hidden widget was easily started twice

---

**Total deviations:** 1 auto-fixed (bug), 1 added by the user, 0 deferred
**Impact on plan:** None

## Verification
- `cargo test`: 47 passed. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`: clean
- Every menu entry chosen in the real menu; window and check mark agree after each. Pin and `settings.json` compared once each.
- No taskbar button after hiding and showing
- Hidden: the renderer of the web view needs less than 0.5 ms CPU time per second instead of 5, the whole widget 20 instead of 37 (debug build, 15 s each)
- "Quit": no process left; position and mode are back after the next start
- Tray icon made to fail by test code, which is not in the code: the header button reads "Close" and ends the program
- Second start while hidden, covered and visible: it ends within about 0.1 s, and the running widget is shown. Covered by another window, it comes to the front, except if it is already the active window (only seen when a test script forced a window above it).
- `--dump` works beside a running widget

## Issues Encountered
- A running widget locks its exe and makes `cargo build` fail. For tests beside it, build with another `CARGO_TARGET_DIR`.
- Several widgets share one WebView2 browser process, so its parent process says nothing about which widget it draws for

## Next Phase Readiness
- Ready for `03-03-PLAN.md` (release build, measurement, README)
- With one widget at a time, `cargo run` only shows an installed widget if that is running. Quit it first.

---
*Phase: 03-widget-behaviour*
*Completed: 2026-12-17*
