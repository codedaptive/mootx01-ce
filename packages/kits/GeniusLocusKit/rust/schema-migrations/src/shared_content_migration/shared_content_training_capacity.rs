// The capacity contract the rebuild's basis training must fit, and the host's physical memory.

use super::SharedContentMigrationError;

/// Conservative five-signal capacity contract. The 320 KiB/content slope is
/// above the measured 26.9 GiB / 98,118-Drawer Rust peak; 2 GiB covers fixed
/// runtime/provider workspaces. Default budget is 80% of physical RAM.
pub struct SharedContentTrainingCapacity;

impl SharedContentTrainingCapacity {
    pub const FIXED_BYTES: u64 = 2 * 1_024 * 1_024 * 1_024;
    pub const BYTES_PER_CONTENT: u64 = 320 * 1_024;

    pub fn required_bytes(content_count: usize) -> u64 {
        Self::FIXED_BYTES
            .saturating_add((content_count as u64).saturating_mul(Self::BYTES_PER_CONTENT))
    }

    pub fn budget_bytes() -> u64 {
        if let Some(explicit) = std::env::var("MOOT_MIGRATION_MEMORY_BUDGET_BYTES")
            .ok()
            .and_then(|raw| raw.parse::<u64>().ok())
            .filter(|value| *value > 0)
        {
            return explicit;
        }
        physical_memory_bytes().unwrap_or(0).saturating_mul(4) / 5
    }

    pub fn require(content_count: usize) -> Result<(), SharedContentMigrationError> {
        Self::require_with_budget(content_count, Self::budget_bytes())
    }

    pub fn require_with_budget(
        content_count: usize,
        budget_bytes: u64,
    ) -> Result<(), SharedContentMigrationError> {
        let required_bytes = Self::required_bytes(content_count);
        if required_bytes > budget_bytes {
            return Err(SharedContentMigrationError::InsufficientTrainingCapacity {
                content_count,
                required_bytes,
                budget_bytes,
            });
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn physical_memory_bytes() -> Option<u64> {
    use std::ffi::{c_char, c_void};
    unsafe extern "C" {
        fn sysctlbyname(
            name: *const c_char,
            oldp: *mut c_void,
            oldlenp: *mut usize,
            newp: *mut c_void,
            newlen: usize,
        ) -> i32;
    }
    let name = b"hw.memsize\0";
    let mut value = 0u64;
    let mut size = std::mem::size_of::<u64>();
    let result = unsafe {
        sysctlbyname(
            name.as_ptr().cast(),
            (&mut value as *mut u64).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (result == 0 && size == std::mem::size_of::<u64>()).then_some(value)
}

#[cfg(target_os = "linux")]
fn physical_memory_bytes() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kib = meminfo.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        (fields.next()? == "MemTotal:")
            .then(|| fields.next()?.parse::<u64>().ok())
            .flatten()
    })?;
    kib.checked_mul(1_024)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn physical_memory_bytes() -> Option<u64> {
    None
}
