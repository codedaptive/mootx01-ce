//! `physical_memory_bytes`: installed physical RAM, one cfg variant per platform; the macOS and Windows variants call the OS through `unsafe` FFI.

/// Detect total installed physical RAM in bytes.
///
/// Used by `ResidentIndexBudget::SystemFraction` to derive an absolute ceiling
/// without a hardcoded constant. Returns `None` on platforms where detection
/// is unavailable or fails — callers interpret `None` as "no cap" (fail-open)
/// so an undetectable platform does not silently degrade every estate onto the
/// disk-backed scan path.
///
/// The implementation is duplicated from `CorpusKit.content_engine::physical_memory_bytes()`
/// because CorpusKit is downstream of PersistenceKit and the topology forbids the
/// reverse dependency. Sharing it would belong in SubstrateTypes, which both kits can depend on.
#[cfg(target_os = "macos")]
pub fn physical_memory_bytes() -> Option<u64> {
    // macOS: sysctl hw.memsize via sysctlbyname (libc, unix-only dep).
    // Returns the machine's total installed DRAM in bytes.
    let mut memsize: u64 = 0;
    let mut size: libc::size_t = std::mem::size_of::<u64>();
    let name = b"hw.memsize\0";
    let ret = unsafe {
        libc::sysctlbyname(
            name.as_ptr() as *const libc::c_char,
            &mut memsize as *mut u64 as *mut libc::c_void,
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if ret == 0 && memsize > 0 { Some(memsize) } else { None }
}

/// Detect total installed physical RAM in bytes.
///
/// See the macOS variant for the full contract. On Linux this reads the
/// `MemTotal` line from `/proc/meminfo` (in kibibytes) and converts to bytes.
#[cfg(target_os = "linux")]
pub fn physical_memory_bytes() -> Option<u64> {
    use std::io::{BufRead, BufReader};
    let file = std::fs::File::open("/proc/meminfo").ok()?;
    let reader = BufReader::new(file);
    for line in reader.lines().flatten() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            // Format: "MemTotal:       <N> kB"
            let kb: u64 = rest
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok())?;
            return Some(kb * 1024);
        }
    }
    None
}

/// Detect total installed physical RAM in bytes.
///
/// See the macOS variant for the full contract. On Windows this calls
/// `GlobalMemoryStatusEx` (kernel32, always linked) using an inline extern
/// declaration to avoid adding the winapi crate as a dependency.
#[cfg(target_os = "windows")]
pub fn physical_memory_bytes() -> Option<u64> {
    // MEMORYSTATUSEX layout from the Windows SDK (64-bit target).
    // All fields must be present for sizeof to match the OS expectation;
    // only `ull_total_phys` is read.
    #[repr(C)]
    struct MEMORYSTATUSEX {
        dw_length:                  u32,
        dw_memory_load:             u32,
        ull_total_phys:             u64,
        ull_avail_phys:             u64,
        ull_total_page_file:        u64,
        ull_avail_page_file:        u64,
        ull_total_virtual:          u64,
        ull_avail_virtual:          u64,
        ull_avail_extended_virtual: u64,
    }
    extern "system" {
        fn GlobalMemoryStatusEx(lp_buffer: *mut MEMORYSTATUSEX) -> i32;
    }
    let mut info = std::mem::MaybeUninit::<MEMORYSTATUSEX>::zeroed();
    unsafe {
        let p = info.as_mut_ptr();
        (*p).dw_length = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(p) != 0 {
            let bytes = info.assume_init().ull_total_phys;
            if bytes > 0 { Some(bytes) } else { None }
        } else {
            None
        }
    }
}

/// Detect total installed physical RAM in bytes.
///
/// See the macOS variant for the full contract. On unrecognised platforms
/// this always returns `None` (fail-open: no cap). A guessed constant is
/// more dangerous than no cap on an unknown platform.
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub fn physical_memory_bytes() -> Option<u64> {
    None
}
