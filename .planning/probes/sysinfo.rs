use std::{thread::sleep, time::{Duration, Instant}};
use sysinfo::{Disks, Networks, System};
fn main() {
    let mut s = System::new().unwrap();
    s.refresh_cpu_all(); s.refresh_memory();
    let mut d = Disks::new_with_refreshed_list().unwrap();
    let mut n = Networks::new_with_refreshed_list().unwrap();
    for _ in 0..3 {
        sleep(Duration::from_secs(1));
        let t = Instant::now(); s.refresh_cpu_all(); let a = t.elapsed();
        let t = Instant::now(); s.refresh_memory(); let b = t.elapsed();
        let t = Instant::now(); d.refresh(true); let c = t.elapsed();
        let t = Instant::now(); n.refresh(true); let e = t.elapsed();
        println!("refresh cost cpu {a:?} mem {b:?} disk {c:?} net {e:?}");
    }
    println!("global {:.1} cores {:?} host {:?} os {:?} up {:?}", s.global_cpu_usage(), System::physical_core_count().ok(), System::host_name().ok(), System::long_os_version().ok(), System::uptime().ok());
    for c in s.cpus() { println!("{} | {} | {:.1}% | {} MHz", c.name(), c.brand(), c.usage(), c.frequency()); }
    println!("mem total {} used {} avail {} swap {}/{}", s.total_memory(), s.used_memory(), s.available_memory(), s.used_swap(), s.total_swap());
    for k in &d { println!("{k:?}\n  usage {:?}", k.usage()); }
    println!("interfaces {}", n.iter().count());
    for (name, i) in n.iter() { println!("{name:?}: {i:?} tx {:?} rx {:?} state {:?}", i.transmit_link_speed(), i.receive_link_speed(), i.operational_state()); }
}
