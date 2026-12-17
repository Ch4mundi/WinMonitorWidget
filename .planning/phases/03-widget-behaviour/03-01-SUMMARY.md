# Phase 3 Plan 1: Settings, Position and Always on Top Summary

**A pin button in the header keeps the widget in front of other windows; this mode and the window position are stored in `settings.json` and survive a restart**

## Accomplishments
- Pin button: blue and filled while the mode is on, with tooltip and `aria-pressed`
- The widget opens where it was closed, also at the very edge of the screen or partly outside it
- First start: top right of the primary monitor
- Back to the top right if the header would be out of reach, e.g. after a monitor was removed
- A missing or broken settings file never stops the start

## Files Created/Modified
- `src/settings.rs` - `Settings`, `Position`, loading and saving (new)
- `src/window.rs` - `WidgetWindow` (window and settings together), `place()` for the start position
- `src/ui.rs` - pin button, saving the position
- `src/main.rs` - loads the settings before the window is built
- `assets/style.css` - look of a mode that is switched on
- `Cargo.toml`, `Cargo.lock` - serde_json

## Decisions Made
- `WidgetWindow` is the only place that changes mode, position or size. The tray menu of 03-02 uses it as well.
- The saved position is the corner of the visible window, not of the invisible frame around it
- The header counts as reachable if 100 x 24 px of it are on a work area

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] tao ignores positions at the edge of the screen**
- **Found during:** Task 1, while reading tao
- **Issue:** tao drops the position of a new window if its corner is on no monitor. That corner includes the invisible frame, so it is at y = -1 for a widget at the top edge. Such a widget would open somewhere else after every start.
- **Fix:** `place()` moves the window right after it was created and before it becomes visible

### Simplified

**2. Position saved with the samples instead of 500 ms after the last move**
- The widget already checks its height with every sample. It now checks its position there too, which needs no timer. It also saves when it is closed, so the last second is not lost.

---

**Total deviations:** 1 auto-fixed (bug), 1 simplified, 0 deferred
**Impact on plan:** None. No scope creep.

## Verification
- `cargo test`: 46 passed. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`: clean
- In the running window, with a settings folder for the test: `WS_EX_TOPMOST` and `settings.json` follow the button. With the mode on, another window cannot cover the widget; with it off, it can.
- Restart: same position at x 300, y 0 (top edge) and at x -300 (partly outside), mode kept
- Moved and closed at once: position saved
- Position on a removed monitor, broken file: opens at the top right
- The button was pressed and the window moved by a script, not with the mouse

## Not verified
- A second monitor, scaling other than 100 %: covered by unit tests only
- Dragging by hand with the new code

## Issues Encountered
A USB stick was plugged in during the test, the first real second drive: shown correctly as "D:" with model, use and rates. With it, the content is too high for 1032 px and scrolls, as with two network connections (see 02-03).

## Next Phase Readiness
- Ready for `03-02-PLAN.md` (tray icon)
- The position is not checked while no samples reach the UI. Hiding the window must therefore save it first, as `WidgetWindow::close()` does.

---
*Phase: 03-widget-behaviour*
*Completed: 2026-12-17*
