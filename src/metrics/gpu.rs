//! GPU load and memory from the Windows performance counters (PDH), as Task Manager shows them.
//!
//! DXGI delivers the names and memory sizes of the GPUs. Both sources know a GPU by its LUID,
//! a number that Windows assigns when the driver starts.

use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::core::{Error, HRESULT, PCWSTR, Result, w};

use super::Gpu;

/// The performance counters of all GPUs, and what is known about each GPU.
pub struct GpuCollector {
    query: PDH_HQUERY,
    engines: PDH_HCOUNTER,
    dedicated: PDH_HCOUNTER,
    shared: PDH_HCOUNTER,
    adapters: Vec<DxgiAdapter>,
}

struct DxgiAdapter {
    luid: u64,
    name: String,
    dedicated_total: u64,
    shared_total: u64,
}

impl GpuCollector {
    pub fn new() -> Result<Self> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: `query` outlives the call, which writes the new handle into it.
        check(unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) })?;
        // From here on, dropping the collector closes the query, also after an error
        let mut collector = Self {
            query,
            engines: PDH_HCOUNTER::default(),
            dedicated: PDH_HCOUNTER::default(),
            shared: PDH_HCOUNTER::default(),
            adapters: list_adapters()?,
        };
        collector.engines = collector.add(w!("\\GPU Engine(*)\\Utilization Percentage"))?;
        collector.dedicated = collector.add(w!("\\GPU Adapter Memory(*)\\Dedicated Usage"))?;
        collector.shared = collector.add(w!("\\GPU Adapter Memory(*)\\Shared Usage"))?;
        Ok(collector)
    }

    /// Adds a counter by its English name, which works on a Windows in any language.
    fn add(&self, path: PCWSTR) -> Result<PDH_HCOUNTER> {
        let mut counter = PDH_HCOUNTER::default();
        // SAFETY: the query is open, `path` is a null-terminated literal, and `counter`
        // outlives the call.
        check(unsafe { PdhAddEnglishCounterW(self.query, path, 0, &mut counter) })?;
        Ok(counter)
    }

    /// Reads all GPUs. The first sample has no load: it needs a previous one.
    pub fn sample(&mut self) -> Vec<Gpu> {
        // SAFETY: the query is open until `self` is dropped. A failure shows up as counters
        // without values below.
        unsafe { PdhCollectQueryData(self.query) };
        let engines = read(self.engines);
        let dedicated = read(self.dedicated).unwrap_or_default();
        let shared = read(self.shared).unwrap_or_default();

        // A restarted driver gets a new LUID
        let known = |adapter: &DxgiAdapter| shared.iter().any(|row| row.luid == adapter.luid);
        if !self.adapters.iter().all(known)
            && let Ok(adapters) = list_adapters()
        {
            self.adapters = adapters;
        }

        self.adapters
            .iter()
            .map(|adapter| Gpu {
                name: adapter.name.clone(),
                load: engines.as_ref().map(|rows| busiest(rows, adapter.luid)),
                dedicated_total: adapter.dedicated_total,
                dedicated_used: sum(&dedicated, adapter.luid) as u64,
                shared_total: adapter.shared_total,
                shared_used: sum(&shared, adapter.luid) as u64,
            })
            .collect()
    }
}

impl Drop for GpuCollector {
    fn drop(&mut self) {
        // SAFETY: the query was opened in `new` and is not used after this.
        unsafe { PdhCloseQuery(self.query) };
    }
}

/// One value of a counter that has many: one per GPU, or one per process and GPU engine.
#[derive(Debug, PartialEq)]
struct Row {
    luid: u64,
    /// The part of the GPU the value belongs to, e.g. "phys_0_eng_0_engtype_3D".
    part: String,
    value: f64,
}

/// Splits the name of a counter instance into LUID and part, e.g.
/// "pid_1234_luid_0x00000000_0x0000D540_phys_0_eng_0_engtype_3D".
fn parse_instance(name: &str) -> Option<(u64, &str)> {
    let (_, rest) = name.split_once("luid_0x")?;
    let (high, rest) = rest.split_once("_0x")?;
    let (low, part) = rest.split_once('_')?;
    let high = u32::from_str_radix(high, 16).ok()?;
    let low = u32::from_str_radix(low, 16).ok()?;
    Some((luid(high, low), part))
}

fn luid(high: u32, low: u32) -> u64 {
    u64::from(high) << 32 | u64::from(low)
}

/// The load of the busiest engine, 0.0 to 1.0. An engine is for example the 3D or the video
/// decoding part; its load is the sum over all processes. Adding up the engines as well could
/// exceed 100 %.
fn busiest(rows: &[Row], luid: u64) -> f64 {
    let mut engines: Vec<(&str, f64)> = Vec::new();
    for row in rows.iter().filter(|row| row.luid == luid) {
        match engines.iter_mut().find(|(part, _)| *part == row.part) {
            Some((_, total)) => *total += row.value,
            None => engines.push((&row.part, row.value)),
        }
    }
    let percent = engines.iter().map(|(_, total)| *total).fold(0.0, f64::max);
    (percent / 100.0).min(1.0)
}

fn sum(rows: &[Row], luid: u64) -> f64 {
    rows.iter()
        .filter(|row| row.luid == luid)
        .map(|row| row.value)
        .sum()
}

/// Reads all values of a counter. `None` if it has none yet.
fn read(counter: PDH_HCOUNTER) -> Option<Vec<Row>> {
    let (mut size, mut count) = (0, 0);
    // SAFETY: without a buffer, the call only writes the needed size in bytes.
    let status = unsafe {
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None)
    };
    if status != PDH_MORE_DATA {
        return None;
    }
    // The buffer holds the items and then their names. u64 gives it the alignment of an item.
    const { assert!(align_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() <= align_of::<u64>()) };
    let mut buffer = vec![0_u64; (size as usize).div_ceil(size_of::<u64>())];
    let items = buffer.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    // SAFETY: `items` points to at least `size` writable bytes with the right alignment.
    check(unsafe {
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(items))
    })
    .ok()?;
    // SAFETY: the successful call has written `count` items to the start of the buffer.
    let items = unsafe { std::slice::from_raw_parts(items, count as usize) };
    let rows = items
        .iter()
        // A process that has just started or ended has no valid value
        .filter(|item| {
            [PDH_CSTATUS_VALID_DATA, PDH_CSTATUS_NEW_DATA].contains(&item.FmtValue.CStatus)
        })
        .filter_map(|item| {
            // SAFETY: the name is a null-terminated string inside `buffer`, which is still alive.
            let name = unsafe { item.szName.to_string() }.ok()?;
            let (luid, part) = parse_instance(&name)?;
            Some(Row {
                luid,
                part: part.to_string(),
                // SAFETY: PDH_FMT_DOUBLE makes this the field that is set.
                value: unsafe { item.FmtValue.Anonymous.doubleValue },
            })
        })
        .collect();
    Some(rows)
}

/// All real GPUs, without the software renderer of Windows.
fn list_adapters() -> Result<Vec<DxgiAdapter>> {
    // SAFETY: no preconditions; the returned interface counts its own references.
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }?;
    let adapters = (0..)
        // SAFETY: the factory is valid. After the last adapter the call returns an error.
        .map_while(|index| unsafe { factory.EnumAdapters1(index) }.ok())
        // SAFETY: the adapter is valid.
        .filter_map(|adapter| unsafe { adapter.GetDesc1() }.ok())
        .filter(|desc| desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
        .map(|desc| DxgiAdapter {
            luid: luid(desc.AdapterLuid.HighPart as u32, desc.AdapterLuid.LowPart),
            name: String::from_utf16_lossy(&desc.Description)
                .trim_end_matches('\0')
                .trim()
                .to_string(),
            dedicated_total: desc.DedicatedVideoMemory as u64,
            shared_total: desc.SharedSystemMemory as u64,
        })
        .collect();
    Ok(adapters)
}

/// PDH functions return 0 for success, else an error code.
fn check(status: u32) -> Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(Error::from_hresult(HRESULT(status as i32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INTEL: u64 = 0xD540;

    fn row(part: &str, value: f64) -> Row {
        Row {
            luid: INTEL,
            part: part.to_string(),
            value,
        }
    }

    #[test]
    fn instance_names_are_split() {
        assert_eq!(
            parse_instance("pid_1234_luid_0x00000000_0x0000D540_phys_0_eng_0_engtype_3D"),
            Some((INTEL, "phys_0_eng_0_engtype_3D"))
        );
        assert_eq!(
            parse_instance("luid_0x00000001_0x0000D540_phys_0"),
            Some((0x1_0000_D540, "phys_0"))
        );
        assert_eq!(parse_instance("_Total"), None);
        assert_eq!(parse_instance("luid_0xXYZ_0x0000D540_phys_0"), None);
    }

    #[test]
    fn load_is_the_busiest_engine_over_all_processes() {
        let rows = [
            row("eng_0_engtype_3D", 30.0),
            row("eng_0_engtype_3D", 25.0),
            row("eng_4_engtype_VideoDecode", 40.0),
            Row {
                luid: 1,
                ..row("eng_0_engtype_3D", 99.0)
            },
        ];
        assert!((busiest(&rows, INTEL) - 0.55).abs() < 1e-9);
    }

    #[test]
    fn load_stays_between_0_and_1() {
        assert_eq!(busiest(&[], INTEL), 0.0);
        assert_eq!(
            busiest(&[row("eng_0", 70.0), row("eng_0", 45.0)], INTEL),
            1.0
        );
    }
}
