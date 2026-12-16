# Phase 2 Plan 1: Live Data and CPU Card Summary

**A sampler thread sends a snapshot every second to a bundle of signals, and the CPU card shows total load, one bar per logical CPU and the last two minutes live**

## Accomplishments
- CPU card: gauge, 12 bars with the exact value as tooltip, name, cores, base clock, chart
- Header shows the real host name
- `Monitor` holds the newest snapshot and seven histories, ready for the other four cards
- The UI thread never waits for a data source; a slow window skips samples instead of falling behind

## Files Created/Modified
- `src/state.rs` - sampler thread, tick schedule, `Monitor` (new)
- `src/ui.rs` - live header and CPU card
- `src/widgets.rs` - `History` type, stable keys and tooltips for the CPU bars
- `src/format.rs` - `clock()`, `hardware_name()` (without "(R)", "(TM)" and "@ ...GHz")
- `src/metrics/mod.rs`, `src/metrics/system.rs` - `Snapshot::complete`
- `src/main.rs` - starts the sampler before the window
- `Cargo.toml`, `Cargo.lock` - tokio (`sync` only; Dioxus uses it already)

## Decisions Made
- The sampler starts before the window, so the first values are there when the page has loaded
- If the sampler thread crashes, the cards lose their values instead of showing old ones as current
- The CPU load is the plain busy time, as sysinfo delivers it and Task Manager shows it here

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] The first sample showed a full CPU**
- **Found during:** Task 2, in the running window
- **Issue:** Without a previous sample, sysinfo reports a load of 100 %, not 0 as assumed in 01-02. All bars were red for about a second after the start.
- **Fix:** Loads of the first sample are 0, and `Snapshot::complete` is false for it. The gauge then shows a dash, and the charts leave this sample out.

**2. [Rule 2 - Missing Critical] No sample directly after a late one**
- **Found during:** Task 1
- **Issue:** On a fixed schedule, the next tick can follow a late sample within milliseconds. A load over such a short time is noise.
- **Fix:** Ticks less than half a period away are left out as well

**3. Text line without "12 threads"**
- The badge shows the threads already, and the line has room for about 40 characters. It stays as approved in 01-01: "6 cores · 1.3 GHz base clock".

---

**Total deviations:** 2 auto-fixed (1 bug, 1 missing critical), 1 text change, 0 deferred
**Impact on plan:** None. No scope creep.

## Verification
- `cargo test`: 26 passed. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`: clean
- One CPU kept busy (CPU 4): bar 4 full, gauge 15 %, Windows counter `% Processor Time` 16 %
- Six CPUs kept busy (0, 2, 4, 6, 8, 10): these six bars full, gauge 62 %, counter 58 % (read a moment earlier)
- Closing the window ends the process and the sampler thread within 0.2 s (2 of 2)
- CPU load compared with the Performance page of Task Manager by the user: it matches. Task Manager runs with admin rights, so a script cannot read it. Windows has two figures: busy time (`% Processor Time`, what the widget shows) and `% Processor Utility`, which includes the turbo clock. With this CPU's low base clock they differ a lot: 16 % and 34 % with one busy CPU, 58 % and 149 % with six. Older Windows versions show the second one in Task Manager.

## Not verified
- The tooltips of the bars were not looked at

## Issues Encountered
The CSS transitions are expensive. Debug build, CPU card live, process tree including WebView2, 25 s each:

| Stylesheet | CPU time per second | Share of 12 CPUs |
|---|---|---|
| as it is | 144 and 281 ms | 1.2 and 2.3 % |
| without the glow of the gauge | 211 ms | 1.8 % |
| without transitions | 28 and 18 ms | 0.2 % |

The limit in the brief is 2 %, and four more cards will become live. Collecting the data costs only about 10 ms per second. The user decided that values may jump, so the transitions of gauge, bars and meters were removed after this plan. Measured again afterwards: 10, 32 and 42 ms per second (0.1 to 0.3 %).

## Next Phase Readiness
- Ready for `02-02-PLAN.md`
- Cards read `Monitor` with `use_context`, and show a dash for loads while `snapshot.complete` is false

---
*Phase: 02-live-cards*
*Completed: 2026-12-16*
