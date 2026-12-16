# Phase 2 Plan 2: RAM and GPU Cards Summary

**The memory card shows use, modules and page file live; the GPU card shows load and shared memory, with one card per GPU**

## Accomplishments
- Memory card: gauge, used and available RAM, "2 × 16 GB · 2 of 2 slots", page file, chart. Manufacturer and part number are in the tooltip of the modules line.
- GPU card: load, name, shared memory, chart; a dedicated GPU also gets its size as badge and a second meter
- Values from the first moment; details and loads follow with the second sample

## Files Created/Modified
- `src/ui.rs` - `MemoryCard`, `GpuCards`, text functions for the modules with tests
- `assets/style.css` - fixed minimum height of the card headers

## Decisions Made
- Equal modules are counted, different ones listed: "1 × 16 GB + 2 × 8 GB · 3 of 4 slots"
- The badge shows the speed of the slowest module, because all run at that speed
- What Windows does not know is left out

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Cards moved down when the memory badge appeared**
- **Found during:** Task 1, in captures of the first seconds
- **Issue:** A card header with a badge is 3 px higher than one without, and the memory badge arrives with the second sample
- **Fix:** Minimum height for all card headers

---

**Total deviations:** 1 auto-fixed (bug), 0 deferred
**Impact on plan:** None. No scope creep.

## Verification
- `cargo test`: 29 passed. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`: clean
- GPU under load (a WebGL page instead of a video, 3 readings): widget 38 to 40 %, Windows counters 35 to 41 %; before and after 3 %, Windows 1 to 3 %
- RAM used and available, and shared GPU memory: within 0.1 GB of Windows, idle and under load
- First values when the window appears, about 1.5 s after the start; all values at 3 s
- Layout with a second, dedicated GPU: checked once with invented values, which are not in the code
- CPU time with three live cards: 20, 31 and 35 ms per second (0.2 to 0.3 % of 12 CPUs, debug build)

## Not verified
- A real dedicated GPU: none in this PC
- The tooltip of the modules line was not looked at

## Issues Encountered
None

## Next Phase Readiness
- Ready for `02-03-PLAN.md`: disk and network cards, window height, visual check by the user

---
*Phase: 02-live-cards*
*Completed: 2026-12-16*
