# Phase 1 Plan 3: Windows Sources Summary

**GPU load and memory from the Windows performance counters, and RAM modules, disk models and unplugged network adapters from WMI, joined with the sysinfo values in one `Collector`**

## Accomplishments
- GPU load of the busiest engine, dedicated and shared memory, for every real GPU
- RAM modules with type, speed and slots; model, type, bus and health of the disk behind each volume
- All physical Ethernet and WLAN adapters, also disconnected ones; virtual and Bluetooth adapters are left out
- `Collector::sample()` is the only thing the UI needs
- Everything works without admin rights

## Files Created/Modified
- `Cargo.toml`, `Cargo.lock` - windows 0.62.2, wmi 0.18.4, serde
- `src/metrics/gpu.rs` - `GpuCollector` (PDH and DXGI)
- `src/metrics/hardware.rs` - `HardwareCollector` (WMI), `merge()` of both adapter lists
- `src/metrics/mod.rs` - `Collector`, and the types `MemoryModules`, `MemoryModule`, `Gpu`, `PhysicalDisk`, `Health`, `AdapterKind`
- `src/metrics/system.rs` - new fields, shared `or_log()`
- `src/dump.rs` - prints the new values

## Decisions Made
- The first sample leaves out the WMI details and comes after about 30 ms, so the window fills at once. The second one adds them.
- Adapters are read again every 5 s, or at once when an interface appears or disappears
- A failed repeated query keeps the last answer and is logged once

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical] Disk details are read again, not only once at start**
- **Found during:** Task 2
- **Issue:** A widget that runs for weeks would go on showing "Healthy" for a failing disk, and a disk plugged in later would have no model
- **Fix:** Read again every 10 minutes, and at once when a volume appears or disappears

**2. [Rule 2 - Missing Critical] GPUs are listed again after a driver restart**
- **Found during:** Task 1
- **Issue:** Windows identifies a GPU by a LUID that changes when its driver restarts. The card would then show no memory until the widget is restarted.
- **Fix:** List the GPUs again when the counters no longer know one

---

**Total deviations:** 2 auto-fixed (missing critical), 0 deferred
**Impact on plan:** None. No scope creep.

## Verification
- `cargo test`: 21 passed. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`: clean
- Shared GPU memory equals the Windows counter (0.6 GB); GPU load within about 1 point, but only with a nearly idle GPU (2 to 3 %)
- Run inside the widget while its window was open: WMI works beside WebView2
- Time per sample (debug build): 10 to 12 ms, 40 to 60 ms when the adapters are read again, 200 ms for the second one; creating the collector about 400 ms
- Not tested: a GPU under load, a dedicated GPU, plugging in a cable or a USB disk, a disk that is not healthy

Dump (host, IP and MAC addresses removed):

```text
CPU      11th Gen Intel(R) Core(TM) i5-11400T @ 1.30GHz
         6 cores, 12 threads, base clock 1296 MHz
         total 23 %
         per logical CPU: 25 11 17 32 33 27 40 15 34 10 22 11
Memory   13.0 of 31.7 GB used
         18.7 GB available
         page file 0.0 of 2.0 GB
         2 of 2 slots used
         16.0 GB DDR4-3200, Samsung M471A2G43AB2-CWE
         16.0 GB DDR4-3200, Samsung M471A2G43BB2-CWE
GPU      Intel(R) UHD Graphics 730
         load 2 %
         dedicated 0.0 of 128 MB, shared 0.6 of 15.8 GB
Volume   C: System (NTFS)
         249 of 475 GB used
         UMIS RPETJ512MGE2QDQ, SSD, NVMe, Some(Healthy)
         read 0 B/s, write 7.8 MB/s
Network  WLAN, connected
         Wlan, Intel(R) Wireless-AC 9560 160MHz
         link 351 Mbit/s down, 117 Mbit/s up
         300 B/s down, 196 B/s up
Network  Ethernet, disconnected
         Ethernet, Intel(R) Ethernet Connection (14) I219-V
Network  WLAN 2, disconnected
         Wlan, Realtek RTL8188EU Wireless LAN 802.11n USB 2.0 Network Adapter
```

## Issues Encountered
After a reboot, the first run took 5.5 s, because Windows starts its WMI service on the first query. Only the hardware details are late then, not the first sample.

## Next Phase Readiness
- Phase 1 complete, ready for phase 2 (`02-01-PLAN.md`)
- Create the `Collector` on the sampler thread: creating it takes about 400 ms, and it must stay on its thread

---
*Phase: 01-foundation*
*Completed: 2026-12-15*
