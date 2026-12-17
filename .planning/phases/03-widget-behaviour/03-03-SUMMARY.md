# Phase 3 Plan 3: Release Build Summary

**A single 7.7 MB exe with icon and version that runs without Rust or the Visual C++ runtime and uses 0.3 to 0.6 % CPU while visible**

## Accomplishments
- Release build: thin LTO, stripped, no console window, icon and version information
- Resource use measured: well below the 2 % target, so nothing had to be removed from the look
- README: what it shows, install, use, build, structure, limits
- Approved by the user

## Measurements

Release build, 60 s each, this PC (12 logical CPUs), `MonitorWidget.exe` plus its own WebView2 processes. CPU from the process times, memory as private working set, GPU from the performance counters.

| | CPU | Memory | GPU (3D) |
|---|---|---|---|
| Visible, run 1 | 0.60 % | 111 MB | 0.21 % |
| Visible, final exe | 0.29 % | 123 MB | 0.20 % |
| Hidden, run 1 | 0.17 % | 113 MB | 0.00 % |
| Hidden, final exe | 0.13 % | 112 MB | 0.00 % |

A further run of 90 s, visible: 0.50 % CPU. `MonitorWidget.exe` itself uses 11 MB; the rest is WebView2. The PC was in use during the runs, which probably explains the spread.

## Files Created/Modified
- `build.rs`, `assets/icon.ico` - icon (16 to 256 px) and version information (new)
- `.cargo/config.toml` - links the C runtime into the program (new)
- `Cargo.toml` - release profile, `winresource`, windows feature `Win32_UI_WindowsAndMessaging`
- `src/main.rs` - message if WebView2 is missing
- `README.md` (new)

## Decisions Made
- `assets/style.css` unchanged: the target is met with the glow effects
- README credits the HeaterShaker UI with its copyright line (MIT)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] The exe needed `VCRUNTIME140.dll`**
- **Found during:** Task 1, list of the required DLLs
- **Issue:** A fresh Windows does not have this file, so the program would not start there
- **Fix:** C runtime linked statically. The list now contains only DLLs that belong to Windows.

**2. [Rule 2 - Missing critical] Without WebView2 the program ended without a message**
- **Found during:** Task 2, simulated with `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` pointing nowhere
- **Issue:** Dioxus panics, and a release build has no console to show it
- **Fix:** Check at the start, with a message box that says what to install

---

**Total deviations:** 2 auto-fixed (missing critical), 0 deferred
**Impact on plan:** None. Both matter for installing the widget on another PC.

## Verification
- `cargo test`: 47 passed. `cargo clippy --all-targets -- -D warnings`: clean
- Started from a folder with a space in its name, with empty user data and only Windows in `PATH`: the window is there after 0.6 s, no console window
- Quit: none of its processes is left
- Commands in the README were run, except `cargo run` for the widget itself, which was started from the built exe

## Issues Encountered
- In the first run the widget was hidden before the test script pressed the button. It did not happen again in 90 s of logging and in the final run. The mouse was in use, so probably a click.

## Not Verified
- A real second PC: the fresh PC was only simulated
- Windows 10, display scaling other than 100 %, a second monitor, a dedicated GPU

## Next Phase Readiness
- Phase 3 and the roadmap are complete

---
*Phase: 03-widget-behaviour*
*Completed: 2026-12-17*
