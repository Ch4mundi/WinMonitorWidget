use std::{collections::HashMap, thread::sleep, time::{Duration, Instant}};
use windows::{core::{w, PCWSTR}, Win32::{Graphics::Dxgi::*, System::Performance::*}};
unsafe fn read(c: PDH_HCOUNTER) -> Vec<(String, f64)> { unsafe {
    let (mut size, mut n) = (0u32, 0u32);
    PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, None);
    if size == 0 { return vec![]; }
    let mut buf = vec![0u64; (size as usize).div_ceil(8)];
    let p = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
    if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, Some(p)) != 0 { return vec![]; }
    std::slice::from_raw_parts(p, n as usize).iter().map(|i| (PCWSTR(i.szName.0).to_string().unwrap_or_default(), i.FmtValue.Anonymous.doubleValue)).collect()
} }
fn main() { unsafe {
    let f: IDXGIFactory1 = CreateDXGIFactory1().unwrap();
    let mut i = 0;
    while let Ok(a) = f.EnumAdapters1(i) { i += 1; let d = a.GetDesc1().unwrap();
        println!("dxgi luid 0x{:08X}_0x{:08X} {:?} dedicated {} shared {} flags {:?}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart, String::from_utf16_lossy(&d.Description).trim_end_matches('\0'), d.DedicatedVideoMemory, d.SharedSystemMemory, d.Flags); }
    let mut q = PDH_HQUERY::default(); PdhOpenQueryW(PCWSTR::null(), 0, &mut q);
    let add = |path: PCWSTR| { let mut c = PDH_HCOUNTER::default(); let r = PdhAddEnglishCounterW(q, path, 0, &mut c); if r != 0 { println!("add failed {r:x}"); } c };
    let eng = add(w!("\\GPU Engine(*)\\Utilization Percentage"));
    let ded = add(w!("\\GPU Adapter Memory(*)\\Dedicated Usage"));
    let sha = add(w!("\\GPU Adapter Memory(*)\\Shared Usage"));
    let dr = add(w!("\\LogicalDisk(*)\\Disk Read Bytes/sec")); let dw = add(w!("\\LogicalDisk(*)\\Disk Write Bytes/sec"));
    let mut disks = sysinfo::Disks::new_with_refreshed_list().unwrap();
    PdhCollectQueryData(q); let mut last = Instant::now();
    for _ in 0..5 {
        sleep(Duration::from_secs(1));
        std::fs::write("junk.bin", vec![7u8; 20_000_000]).unwrap();
        let t = Instant::now(); PdhCollectQueryData(q);
        let e = read(eng); let (d, s) = (read(ded), read(sha)); let cost = t.elapsed();
        let mut per: HashMap<String, f64> = HashMap::new();
        for (n, v) in &e { if let Some(p) = n.find("luid_") { *per.entry(n[p..].to_string()).or_default() += v; } }
        let mut top: Vec<_> = per.into_iter().filter(|x| x.1 > 0.05).collect(); top.sort_by(|a, b| b.1.total_cmp(&a.1)); top.truncate(3);
        println!("cost {cost:?} engines {} top {top:?}\n  ded {d:?} shared {s:?}", e.len());
        disks.refresh(true); let dt = last.elapsed().as_secs_f64(); last = Instant::now();
        println!("  pdh disk r {:?} w {:?}", read(dr).iter().filter(|x| x.0 == "C:").map(|x| x.1 as u64).collect::<Vec<_>>(), read(dw).iter().filter(|x| x.0 == "C:").map(|x| x.1 as u64).collect::<Vec<_>>());
        for k in &disks { let u = k.usage(); println!("  sysinfo disk r {} w {}", (u.read_bytes as f64 / dt) as u64, (u.written_bytes as f64 / dt) as u64); }
    }
    let _ = std::fs::remove_file("junk.bin");
} }
