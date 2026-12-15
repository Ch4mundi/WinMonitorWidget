use std::{collections::HashMap, time::Instant};
use wmi::{Variant, WMIConnection};
fn q(ns: &str, sql: &str) {
    let t = Instant::now();
    let r = WMIConnection::with_namespace_path(ns).and_then(|c| c.raw_query::<HashMap<String, Variant>>(sql));
    println!("--- {sql} ({:?})", t.elapsed());
    match r { Ok(rows) => for r in rows { println!("{r:?}"); }, Err(e) => println!("ERR {e}") }
}
fn main() {
    q("ROOT\\CIMV2", "SELECT Manufacturer,PartNumber,Capacity,Speed,ConfiguredClockSpeed,SMBIOSMemoryType,DeviceLocator FROM Win32_PhysicalMemory");
    q("ROOT\\CIMV2", "SELECT MemoryDevices FROM Win32_PhysicalMemoryArray");
    q("ROOT\\Microsoft\\Windows\\Storage", "SELECT DeviceId,FriendlyName,MediaType,BusType,Size,HealthStatus FROM MSFT_PhysicalDisk");
    q("ROOT\\Microsoft\\Windows\\Storage", "SELECT DiskNumber,DriveLetter FROM MSFT_Partition");
    q("ROOT\\StandardCimv2", "SELECT Name,InterfaceDescription,InterfaceIndex,HardwareInterface,Virtual,MediaConnectState,InterfaceOperationalStatus,NdisPhysicalMedium,PermanentAddress,ReceiveLinkSpeed,TransmitLinkSpeed FROM MSFT_NetAdapter WHERE HardwareInterface = TRUE");
}
