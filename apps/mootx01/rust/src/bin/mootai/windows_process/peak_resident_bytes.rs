//! `peak_resident_bytes` on Windows: the peak working set.

use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// This process's peak working set in bytes, from GetProcessMemoryInfo.
pub(crate) fn peak_resident_bytes() -> Option<i64> {
    let size = u32::try_from(std::mem::size_of::<PROCESS_MEMORY_COUNTERS>()).ok()?;
    let mut counters = PROCESS_MEMORY_COUNTERS { cb: size, ..Default::default() };
    // SAFETY: the current-process pseudo-handle is valid, and counters is writable
    // for size bytes with cb set to that size.
    if unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) } == 0 { return None; }
    i64::try_from(counters.PeakWorkingSetSize).ok()
}
