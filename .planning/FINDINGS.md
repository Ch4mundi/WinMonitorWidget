# Findings

Measured on this PC on 2026-12-15 with throwaway programs, without admin rights. Their sources are in `.planning/probes/`. They are reference code, not part of the build.

## Data sources

| Value | Source | Result |
|---|---|---|
| CPU load, total and per logical CPU | sysinfo 0.40.5 | Works, 12 CPUs |
| RAM and page file use | sysinfo | Works |
| Volume size, free space, read/write bytes | sysinfo `Disks` | Works; rates match the Windows counters within about 0.1 % |
| Network bytes, IP, MAC, link speed | sysinfo `Networks` | Works, but only lists **active** adapters |
| All physical adapters incl. unplugged | WMI `ROOT\StandardCimv2`, `MSFT_NetAdapter WHERE HardwareInterface = TRUE` | Works; excludes Bluetooth. `Name` equals the sysinfo interface name |
| RAM modules | WMI `ROOT\CIMV2`, `Win32_PhysicalMemory`, `Win32_PhysicalMemoryArray` | Works |
| Disk model, type, bus, health | WMI `ROOT\Microsoft\Windows\Storage`, `MSFT_PhysicalDisk` | Works |
| Drive letter to disk | same namespace, `MSFT_Partition` (`DiskNumber` = `MSFT_PhysicalDisk.DeviceId`) | Works |
| GPU name, memory limits | DXGI `GetDesc1` | Works |
| GPU load, memory in use | PDH counters | Works, about 1.2 ms per sample |

Cost per sample (debug build): CPU, RAM and disk under 1 ms each, network about 10 ms. First WMI queries take 100 to 220 ms each, so never run them on the UI thread.

## Traps

- **Do not use sysinfo's `gpu` feature.** Its `used_memory` is the memory of the calling process only (0 bytes here, while 915 MB were in use), and it leaves out shared memory, which is all that an integrated GPU uses. Its load adds up all engines, so it can exceed 100 %.
- **GPU load** is, like in Task Manager, the busiest engine: add up the processes per engine (`luid_..._eng_N`), then take the maximum. Instance names look like `pid_1234_luid_0x00000000_0x0000D540_phys_0_eng_0_engtype_3D`.
- **GPU adapters**: skip those with `DXGI_ADAPTER_FLAG_SOFTWARE` (flags 2, "Microsoft Basic Render Driver"). Match DXGI to PDH by LUID.
- **PDH** needs two collections before it has rates. Use `PdhAddEnglishCounterW`: Windows is German here, and localized names would break.
- **sysinfo 0.40 API**: constructors return `Result`. Iterate with `for disk in &disks` (there is no `list()`). Interface names are `OsString`.
- **Disk differences** from sysinfo (`read_bytes`, `written_bytes`) contain the whole total for a disk that has just appeared. Use the totals; `Rates` in `src/metrics/system.rs` does.
- **The first CPU load** from sysinfo is 100 %, because it has no previous sample. `Snapshot::complete` is false then.
- **CPU load** from sysinfo is the busy time (`% Processor Time`). `% Processor Utility` includes the turbo clock and is two to three times as high on this PC. Task Manager on this Windows shows the busy time, as the user checked.
- **CSS transitions** cost up to ten times more CPU than everything else together (numbers in `02-01-SUMMARY.md`). The user chose to let values jump: do not add transitions to anything that changes every second.
- **CPU frequency** from sysinfo is the constant base clock (1296 MHz). Label it "base clock", never "current".
- **WMI values**: `DriveLetter` is `"\0"` for partitions without one; `PartNumber` has trailing spaces; link speeds are NULL when disconnected.
- **`WMIConnection`** belongs to the thread that created it. Create it on the sampler thread.

Codes: `SMBIOSMemoryType` 24 DDR3, 26 DDR4, 34 DDR5, 30 LPDDR4, 35 LPDDR5. `MediaType` 3 HDD, 4 SSD. `BusType` 7 USB, 11 SATA, 17 NVMe. `HealthStatus` 0 healthy, 1 warning, 2 unhealthy. `NdisPhysicalMedium` 0 and 14 Ethernet, 1 and 9 WLAN. `MediaConnectState` 1 connected, 2 disconnected.

## Versions

dioxus `=0.7.10` (`desktop`), sysinfo 0.40.5 (`system`, `disk`, `network`, no default features), wmi 0.18.4 (no default features), windows 0.62.2 (the version sysinfo and wmi already use; Dioxus brings its own 0.61.3).

## Dioxus window

`.planning/probes/window.rs` **compiles** with every call the widget needs (frameless, skip taskbar, shadow, drag, tray menu, hide, always on top). Plan 01-01 confirmed the frameless window, dragging and the missing taskbar button. Plan 03-01 confirmed the always-on-top switch, plan 03-02 tray and hiding.

- `Config::new()` turns always-on-top on in debug builds, but `with_window` replaces that. Always pass a `WindowBuilder`.
- Debug builds restore size and position from a temp file unless both are set explicitly. Always set both.
- Closing with `WindowCloseBehaviour::WindowHides` only hides. To quit: `set_close_behavior(WindowCloses)`, then `close()`.
- A left click on the tray icon shows the window without telling the program. `with_tray_icon_show_window_on_click(false)` turns that off; `src/tray.rs` does it instead.
- `use_tray_menu_event_handler` never hears anything in 0.7.10. Tray menu events arrive at `use_muda_event_handler` (reason in `src/tray.rs`).
- Dioxus stores WebView2 data in `%LOCALAPPDATA%\<exe name>`.
- The shadow adds an invisible frame: with position 40,36 the outer window is 436x969, but the client area starts at 48,37. `src/window.rs` works with the visible client area.
- tao ignores the position of a new window if its corner, including that frame, is on no monitor (y = -1 at the top edge). `place()` in `src/window.rs` therefore moves the window from `Config::with_on_window`, before it becomes visible.
- `WS_CAPTION` and `WS_EX_APPWINDOW` are always set by tao, so they say nothing about the look. tao removes the taskbar button with `ITaskbarList::DeleteTab`. `WidgetWindow::show()` removes it again after hiding and showing.
- The widget probably appears in Alt+Tab because of `WS_EX_APPWINDOW` (not checked).
- A running widget locks its exe: close it before `cargo build`.

## Release build

- Without `+crt-static` (`.cargo/config.toml`) the exe needs `VCRUNTIME140.dll`, which a fresh Windows does not have.
- Without the WebView2 Runtime Dioxus panics, and a release build shows nothing. `main.rs` checks for it first.
