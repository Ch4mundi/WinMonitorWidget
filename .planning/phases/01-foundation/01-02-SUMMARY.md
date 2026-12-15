# Phase 1 Plan 2: Collector Core Summary

**CPU, RAM, volume and network values collected with sysinfo into plain data types, with rates computed from the really elapsed time, and printed by `cargo run -- --dump`**

## Accomplishments
- `SystemCollector::sample()` returns a `Snapshot` without any sysinfo type
- A source that cannot be opened is logged and leaves only its own values empty
- `--dump` prints everything without opening a window; an unknown option prints the usage and exits with 2
- 11 unit tests for rates and formatting

## Files Created/Modified
- `Cargo.toml`, `Cargo.lock` - sysinfo 0.40.5 (`system`, `disk`, `network`)
- `src/metrics/mod.rs` - `Snapshot`, `Cpu`, `Memory`, `Volume`, `Adapter`
- `src/metrics/system.rs` - `SystemCollector` and `Rates`
- `src/format.rs` - `bytes`, `bytes_of`, `rate`, `link_speed`, `percent`
- `src/dump.rs` - the `--dump` output
- `src/main.rs` - option handling, `open_window()`

## Decisions Made
- Loads are fractions from 0.0 to 1.0 (`f64`), not percent as `f32`: `widgets.rs` expects the same
- `Snapshot.cpu` and `.memory` are `Option`, so a card can tell "no values" from 0
- At most three digits before the unit changes: 1000 KB is shown as "1.0 MB"
- `percent()` returns no sign, because the gauge draws it as its unit

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Rates from running totals instead of sysinfo's differences**
- **Found during:** Task 1
- **Issue:** For a disk that appears while the program runs, sysinfo reports everything it has transferred so far as one difference. A USB stick would cause a false spike.
- **Fix:** `Rates` remembers the totals per name; something new starts at 0
- **Verification:** Unit tests for new, returning and reset counters

### Changes to the plan
- `Adapter` has no `kind` and `description` yet. sysinfo cannot fill them, and fields that are never used fail clippy. Plan 01-03 adds them.
- The dump is in `src/dump.rs`, not in `main.rs`, because plan 01-03 extends it
- `bytes_of()` ("11.3 of 31.7 GB") was added; the meters in phase 2 use it too

---

**Total deviations:** 1 auto-fixed (bug), 0 deferred
**Impact on plan:** Plan 01-03 was adjusted to match. No scope creep.

## Verification
- `cargo test`: 11 passed. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`: clean
- RAM total and C: capacity equal the values from Windows
- Disk and network rates and link speeds match the raw Windows counters
- CPU load within 1 to 7 points of Windows, measured over about 1.5 s instead of 1 s
- The window still opens

Dump (IP and MAC address removed):

```text
CPU      11th Gen Intel(R) Core(TM) i5-11400T @ 1.30GHz
         6 cores, 12 threads, base clock 1296 MHz
         total 23 %
         per logical CPU: 27 5 14 5 14 33 31 66 39 12 19 12
Memory   13.2 of 31.7 GB used
         18.5 GB available
         page file 0.0 of 2.0 GB
Volume   C: System (NTFS)
         249 of 475 GB used
         read 14.5 MB/s, write 13.1 MB/s
Network  WLAN, connected
         link 866.7 Mbit/s down, 866.7 Mbit/s up
         63 B/s down, 85 B/s up
```

## Issues Encountered
None.

## Next Phase Readiness
- Ready for `01-03-PLAN.md`: GPU, RAM modules, disk models, unplugged adapters
- The WLAN link speed changes often (117 to 867 Mbit/s seen), so its text must not move the layout

---
*Phase: 01-foundation*
*Completed: 2026-12-15*
