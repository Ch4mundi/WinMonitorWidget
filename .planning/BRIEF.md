# WinMonitorWidget

**One-liner**: A frameless desktop widget in Rust that shows live CPU, RAM, GPU, disk and network data in the look of the HeaterShaker UI.

## Problem

Seeing what the PC is doing means opening Task Manager and switching between its tabs. This widget shows everything in one narrow column that can stay visible at the screen edge.

## Success Criteria

How we know it worked:

- [x] CPU: total load and one bar per logical CPU (12 on this PC), updated every second
- [x] RAM: total, used and available, plus type, speed and modules (here: 2 x 16 GB DDR4-3200)
- [x] GPU: name, load, and memory in use including shared memory (here: Intel UHD Graphics 730)
- [x] Disk: every local volume with model, capacity and used space, plus read and write rates
- [x] Network: every physical Ethernet and WLAN adapter with IP, MAC, link speed and rates; an unplugged port is shown as "Disconnected"
- [x] Always-on-top mode, switchable in the header and in the tray menu, remembered after a restart
- [x] Looks like the HeaterShaker UI: dark cards, glowing gauges, sparklines
- [x] The widget and its WebView2 processes use less than 2 % of total CPU on average

## Constraints

- Rust 2024, Dioxus desktop 0.7.10 (what the HeaterShaker UI uses; 0.8 is still alpha)
- Windows 11, runs without admin rights
- About 420 px wide, must fit a 1920x1080 screen (1032 px above the taskbar)
- Look taken from `C:\Source\SiLA2\sila_rust\examples\heater-shaker-ui` (MIT)

## Out of Scope

- Linux and macOS
- Temperatures and fan speeds (need a kernel driver or admin rights)
- Process list, alerts, history beyond 2 minutes
- Virtual, Bluetooth and VPN adapters; network drives
- Start with Windows, installer, auto-update
- Theme editor or settings window
