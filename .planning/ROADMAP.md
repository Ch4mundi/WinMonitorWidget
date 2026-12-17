# Roadmap: WinMonitorWidget

## Overview

Phase 1 builds the two halves separately: a frameless window in the HeaterShaker look with placeholder values, and a data collector that can be checked from the command line. Phase 2 connects them, card by card. Phase 3 makes it a real widget: always-on-top mode, tray icon, remembered position, release build.

## Phases

- [x] **Phase 1: Foundation** - Window, styling, and a collector for all values
- [x] **Phase 2: Live cards** - CPU, RAM, GPU, disk and network cards with live data
- [x] **Phase 3: Widget behaviour** - Always-on-top mode, tray, saved position, release build

## Phase Details

### Phase 1: Foundation
**Goal**: The styled window opens, and `cargo run -- --dump` prints every value the widget will show
**Depends on**: Nothing (first phase)
**Plans**: 3 plans

Plans:
- [x] 01-01: Frameless window, stylesheet, gauge/sparkline/meter components (ends with a visual check)
- [x] 01-02: Collector core with sysinfo: CPU, RAM, volumes, network rates, `--dump`
- [x] 01-03: Windows sources: GPU counters (PDH/DXGI), RAM modules, disk models, adapters (WMI)

### Phase 2: Live cards
**Goal**: All five cards show live data
**Depends on**: Phase 1
**Plans**: 3 plans

Plans:
- [x] 02-01: Sampler thread, UI state, CPU card with one bar per logical CPU
- [x] 02-02: RAM and GPU cards
- [x] 02-03: Disk and network cards, window height follows content (ends with a visual check)

### Phase 3: Widget behaviour
**Goal**: A release program that behaves like a desktop widget
**Depends on**: Phase 2
**Plans**: 3 plans

Plans:
- [x] 03-01: Settings file, saved position, always-on-top mode in the header
- [x] 03-02: Tray icon and menu, hide and quit (ends with a behaviour check)
- [x] 03-03: Release build, resource measurement, README (ends with a final check)

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Foundation | 3/3 | Complete | 2026-12-15 |
| 2. Live cards | 3/3 | Complete | 2026-12-16 |
| 3. Widget behaviour | 3/3 | Complete | 2026-12-17 |
