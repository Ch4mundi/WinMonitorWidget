# Phase 1 Plan 1: Window and Styling Summary

**Frameless 420x960 Dioxus window in the HeaterShaker look, with five cards (CPU, memory, GPU, disk, network) built from reusable gauge, sparkline, meter and CPU bar components**

## Accomplishments
- Window without title bar and taskbar button, moved by its header and closed with its own button
- Four components in `src/widgets.rs` that know nothing about data sources
- Five cards with fixed example values, each in its own color
- Look approved by the user

## Files Created/Modified
- `Cargo.toml`, `Cargo.lock` - dioxus `=0.7.10` with feature `desktop`
- `src/main.rs` - window setup
- `src/ui.rs` - App, header, five cards, invented sample curves
- `src/widgets.rs` - `Gauge`, `Sparkline`, `Meter`, `CoreBars`, `HISTORY_LENGTH`; all fractions are 0.0 to 1.0
- `assets/style.css` - reduced HeaterShaker stylesheet

## Decisions Made
- `CoreBars` sits beside the gauge, not below it: saves about 60 px of height
- CPU bars use only the orange, because the second CPU color is too close to the red for loads above 85 %
- Second chart line: teal for disk, blue for network, so both lines are easy to tell apart
- Gauge cropped at its open bottom, charts 36 px high: both save height

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical] Header stays visible while scrolling**
- **Found during:** Task 1
- **Issue:** Without a title bar, a scrolled-away header leaves no way to move or close the window
- **Fix:** Sticky header that repeats the page background

**2. [Rule 2 - Missing Critical] Only the left mouse button starts a drag**
- **Found during:** Task 1
- **Issue:** Windows ends the move when the left button is released, so a right click could leave the window stuck to the mouse
- **Fix:** Check `trigger_button()` before `drag()`

**3. [Rule 1 - Bug] 0/0 counts as 0**
- **Found during:** Task 2
- **Issue:** A NaN fraction (for example a page file of size 0) made the style invalid and drew a full gauge
- **Fix:** `limit()` in `src/widgets.rs`

**4. [Rule 1 - Bug] Chart label unreadable where a line crosses it**
- **Found during:** Task 2
- **Fix:** Dark halo around the label

---

**Total deviations:** 4 auto-fixed (2 missing critical, 2 bugs), 0 deferred
**Impact on plan:** None on later plans. No scope creep.

## Verification
- `cargo build`, `cargo clippy -- -D warnings` and `cargo fmt --check`: clean
- Client area 420x960, no taskbar button in 5 of 5 checked starts, close button ends the process
- Components checked with 2, 16, 24 and 64 CPUs, empty, short and too long histories, and long names
- Not tested: release build, display scaling other than 100 %

## Issues Encountered
None. The differences between the probe and the real window are in `.planning/FINDINGS.md`.

## Next Phase Readiness
- Ready for `01-02-PLAN.md`
- Content height is 997 px. A second disconnected adapter adds about 22 px, so about 1019 of 1032 px: plan 02-03 has little room to spare

---
*Phase: 01-foundation*
*Completed: 2026-12-15*
