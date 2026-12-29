use super::PeakMethod;

pub fn peak_bytes(method: PeakMethod) -> Result<i64, String> {
    match method {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        PeakMethod::RuMaxrss => {
            let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
            if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) } != 0 {
                return Err(format!("ru_maxrss: {}", std::io::Error::last_os_error()));
            }
            let scale = if cfg!(target_os = "linux") { 1024 } else { 1 };
            Ok(i64::from(usage.ru_maxrss) * scale)
        }
        #[cfg(target_os = "macos")]
        PeakMethod::PhysFootprint => phys_footprint(),
        #[cfg(target_os = "linux")]
        PeakMethod::VmHwm => {
            let status = std::fs::read_to_string("/proc/self/status").map_err(|error| format!("vm_hwm: {error}"))?;
            status.lines().find_map(|line| line.strip_prefix("VmHWM:"))
                .and_then(|value| value.trim().strip_suffix("kB"))
                .and_then(|kb| kb.trim().parse::<i64>().ok())
                .and_then(|kb| kb.checked_mul(1024))
                .ok_or_else(|| "vm_hwm: invalid or missing VmHWM in /proc/self/status".into())
        }
        _ => Err(format!("{} is unavailable on {}", method.as_str(), std::env::consts::OS)),
    }
}

#[cfg(target_os = "macos")]
fn phys_footprint() -> Result<i64, String> {
    const TASK_VM_INFO: libc::task_flavor_t = 22;
    #[repr(C)]
    #[derive(Default)]
    struct TaskVmInfoRev3 {
        virtual_size: u64,
        region_count: i32,
        page_size: i32,
        resident_size_and_peak: [u64; 2],
        device_internal_external_reusable: [u64; 8],
        purgeable: [u64; 3],
        compressed: [u64; 3],
        phys_footprint: u64,
        min_address: u64,
        max_address: u64,
        ledger_phys_footprint_peak: i64,
        other_ledgers: [i64; 20],
    }
    let mut info = TaskVmInfoRev3::default();
    let words = u32::try_from(size_of::<TaskVmInfoRev3>() / size_of::<libc::integer_t>())
        .map_err(|error| error.to_string())?;
    let mut count = words;
    #[allow(deprecated)]
    let status = unsafe {
        libc::task_info(libc::mach_task_self(), TASK_VM_INFO, std::ptr::from_mut(&mut info).cast(), &mut count)
    };
    if status != 0 || count < words {
        return Err(format!("phys_footprint: task_info returned {status} with {count} words"));
    }
    Ok(info.ledger_phys_footprint_peak)
}
