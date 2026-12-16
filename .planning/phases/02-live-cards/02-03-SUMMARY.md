# Phase 2 Plan 3: Disk and Network Cards, Window Height Summary

**Disk card per volume with model, health and rates, network card with all physical adapters, and a window that always has the height of its content**

## Accomplishments
- Disk card: use, model, type, file system, read and write rates per volume; red bar above 90 % use; red badge for a disk that is not healthy
- Network card: link speed, hardware, IP, MAC and rates per connected adapter; one line per disconnected adapter
- Both charts scale to their highest visible value and show it, e.g. "last 2 min · up to 10.9 MB/s"
- The window grows and shrinks with its content, stays above the taskbar, and scrolls only if the screen is too low
- No example values left; look approved by the user

## Files Created/Modified
- `src/ui.rs` - `DiskCard`, `NetworkCard`, text functions with tests
- `src/window.rs` - `fit_height()` (new)
- `src/widgets.rs` - scale in the chart label, red meter
- `src/format.rs` - `link_speeds()`: "351 / 117 Mbit/s" if the directions differ
- `src/metrics/mod.rs` - `Health` can be ordered, for the worst of several disks
- `assets/style.css` - error badge, red meter, space between several drives or adapters
- `Cargo.toml` - windows feature `Win32_Graphics_Gdi` for the work area of a monitor

## Decisions Made
- The window gets its height with the first complete sample, so it changes only once after the start. The height is checked again with every sample, because the window may be on another monitor or the taskbar may have changed.
- If the window would reach below the taskbar, it moves up. A window that the user placed partly off the screen stays there until its height changes.
- The network card appears with the second sample: before that, virtual adapters cannot be told from real ones
- With Ethernet and WLAN connected at once, the content is about 65 px too high for 1032 px, and the widget scrolls. The user decided to keep the sizes as they are.

## Deviations from Plan

**1. Words instead of arrows, no type badge per adapter**
- "Down" and "Up" stay as approved in 01-01, like "Read" and "Write" on the disk card
- A badge "WLAN" beside an adapter called "WLAN" would say nothing new; the line with the hardware tells the type

---

**Total deviations:** 1 text change, 0 auto-fixed, 0 deferred
**Impact on plan:** None. No scope creep.

## Verification
- `cargo test`: 37 passed. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`: clean
- Writing a file: 100 MB/s, Windows counter 101 MB/s. Reading: 204 and 198 MB/s. A download: 5.1 MB/s in one second, 3.0 MB/s on average over three seconds, fluctuating.
- Window 420x1023 at the bottom edge of the work area (1032 px), no scrollbar; one change of size after the start
- `onresize` fires reliably, also for changes while running (an adapter removed, added and added again by test code)
- Two connected adapters, a full USB drive and a warning: checked with invented values, which are not in the code
- CPU time with all five cards live: 34, 40 and 45 ms per second (0.3 to 0.4 % of 12 CPUs, debug build)
- Checked and approved by the user

## Not verified
- Scaling other than 100 %, a second monitor, a real USB drive, a disk that is really not healthy

## Issues Encountered
None

## Next Phase Readiness
- Phase 2 complete, ready for phase 3 (`03-01-PLAN.md`)
- `fit_height()` can move the window up. Plan 03-01 saves the position, so it has to expect moves that do not come from the user.

---
*Phase: 02-live-cards*
*Completed: 2026-12-16*
