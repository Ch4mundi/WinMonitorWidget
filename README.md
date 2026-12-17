# WinMonitorWidget

A desktop widget for Windows that shows live what the PC is doing: CPU, memory, GPU, disks and network in one narrow column. Built with Rust and [Dioxus](https://dioxuslabs.com).

It has no title bar and no taskbar button. Drag it by its header, pin it above other windows, or hide it in the tray. It does not need admin rights.

## What it shows

| Card | Values | Source |
|---|---|---|
| CPU | Total load, one bar per logical CPU, model, cores, base clock | [sysinfo](https://crates.io/crates/sysinfo) |
| Memory | Used and available RAM, page file, type, speed and modules | sysinfo, WMI |
| GPU | Load of the busiest engine, dedicated and shared memory; one card per GPU | Windows performance counters, DXGI |
| Disk | Every local volume: used space, model, type, file system, health, read and write rate | sysinfo, WMI |
| Network | Every physical Ethernet and WLAN adapter: IP and MAC address, link speed, download and upload rate | sysinfo, WMI |

The values are updated every second, the charts cover the last two minutes.

## Install it

There is no installer. The program is the single file `WinMonitorWidget.exe` from a release build (see below).

1. Copy `WinMonitorWidget.exe` to the other PC, for example to `%LOCALAPPDATA%\Programs\WinMonitorWidget`.
2. Start it by double click. The program is not signed, so Windows may warn about an unknown publisher: choose "More info", then "Run anyway". Where Smart App Control is turned on, Windows can block it completely.
3. To start it with Windows, press Win+R, enter `shell:startup`, and put a shortcut to `WinMonitorWidget.exe` into the folder that opens.

The other PC needs 64-bit Windows 11. Rust and the Visual C++ runtime are not needed. Windows 10 is untested. It also needs the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), which is part of Windows 11; if it is missing, the program says so.

**Update:** choose "Quit" in the tray menu, then replace the file. Version 0.1.0 was still called `MonitorWidget`: remove it as described below, with that name.

**Remove:** choose "Quit", then delete the file, the shortcut, and the folders `%APPDATA%\WinMonitorWidget` (settings) and `%LOCALAPPDATA%\WinMonitorWidget` (data of the web view).

## Use it

| Action | How |
|---|---|
| Move | Drag the header. The position is remembered. |
| Always on top | Pin button in the header, or tray menu |
| Hide | X button in the header, Alt+F4, or tray menu |
| Show | Left click on the tray icon, or start the program again |
| Quit | Right click on the tray icon, "Quit" |

Windows may put the tray icon behind the arrow (^) next to the clock. You can drag it out from there.

The settings are in `%APPDATA%\WinMonitorWidget\settings.json`. If you delete the file while the widget is not running, it starts at the top right again.

## Build it

You need [Rust](https://rustup.rs) with the MSVC toolchain, and the Visual Studio Build Tools with the Windows SDK.

```bash
cargo run                # the widget
cargo run -- --dump      # print all values once, without a window
cargo test
cargo build --release    # creates target/release/WinMonitorWidget.exe
```

The first build takes several minutes, because it compiles Dioxus. Quit a running widget before you build: it locks its exe file, and `cargo run` would only bring the running one to the front.

`--dump` prints to the console in debug builds only. A release build has no console, so redirect its output into a file.

## How it works

| File | Content |
|---|---|
| `src/main.rs` | Command line and window |
| `src/metrics/` | Collects the values: `system.rs` (sysinfo), `hardware.rs` (WMI), `gpu.rs` (performance counters, DXGI) |
| `src/state.rs` | Takes a sample every second on its own thread and brings it to the cards |
| `src/ui.rs` | The cards |
| `src/widgets.rs` | Gauge, chart, meter and CPU bars |
| `src/format.rs` | Numbers as text |
| `src/window.rs` | Position, height, always on top, hide and show |
| `src/tray.rs` | Tray icon and its menu |
| `src/instance.rs` | Makes sure that only one widget runs |
| `src/settings.rs` | The settings file |
| `src/dump.rs` | `--dump` |
| `assets/style.css` | The look; compiled into the program |
| `build.rs` | Icon and version information of the exe |

While the widget is hidden, it keeps collecting values but draws nothing. So the charts have no gap when it comes back.

## Known limits

- Windows only.
- The CPU clock is the base clock, not the current one.
- No temperatures or fan speeds: they need a driver or admin rights.
- Network drives and virtual, VPN and Bluetooth adapters are not shown.
- With many drives or adapters, the content can be higher than the screen. It then scrolls.

## License

MIT, see [LICENSE](LICENSE).

The look is taken from the HeaterShaker UI, an example in [sila_rust](https://gitlab.com/SiLA2/sila_rust), also under the MIT license: Copyright (c) 2025-2026 SiLA Non-Profit Organisation, Lukas Weber, Christoph Pohl.
