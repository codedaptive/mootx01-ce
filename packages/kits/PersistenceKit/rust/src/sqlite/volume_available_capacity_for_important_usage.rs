use std::ffi::c_void;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

const CF_NUMBER_SINT64_TYPE: isize = 4;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFURLVolumeAvailableCapacityForImportantUsageKey: *const c_void;
    fn CFURLCreateFromFileSystemRepresentation(
        allocator: *const c_void,
        buffer: *const u8,
        buf_len: isize,
        is_directory: u8,
    ) -> *const c_void;
    fn CFURLCopyResourcePropertyForKey(
        url: *const c_void,
        key: *const c_void,
        value: *mut *const c_void,
        error: *mut *const c_void,
    ) -> u8;
    fn CFGetTypeID(cf: *const c_void) -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFNumberGetValue(number: *const c_void, the_type: isize, value_ptr: *mut c_void) -> u8;
    fn CFRelease(cf: *const c_void);
}

type CopyResourceProperty =
    unsafe extern "C" fn(*const c_void, *const c_void, *mut *const c_void, *mut *const c_void) -> u8;

pub(super) fn volume_available_capacity_for_important_usage(dir: &Path) -> Option<i64> {
    important_usage_capacity_with(dir, CFURLCopyResourcePropertyForKey)
}

fn important_usage_capacity_with(dir: &Path, copy: CopyResourceProperty) -> Option<i64> {
    let bytes = dir.as_os_str().as_bytes();
    let len = isize::try_from(bytes.len()).ok()?;
    // SAFETY: `bytes` is a live buffer of `len` bytes for the whole call, and a null allocator selects the default allocator.
    let url = unsafe { CFURLCreateFromFileSystemRepresentation(ptr::null(), bytes.as_ptr(), len, 1) };
    if url.is_null() {
        return None;
    }
    let mut value: *const c_void = ptr::null();
    // SAFETY: `url` is a live CFURL, the key is a CoreFoundation constant, `value` is a valid out-pointer and a null error pointer is allowed.
    let copied = unsafe {
        copy(
            url,
            kCFURLVolumeAvailableCapacityForImportantUsageKey,
            &mut value,
            ptr::null_mut(),
        )
    };
    // SAFETY: `url` came from a Create call, is released exactly once, and is not used after this line.
    unsafe { CFRelease(url) };
    if value.is_null() {
        return None;
    }
    let capacity = if copied != 0 { number_as_i64(value) } else { None };
    // SAFETY: a non-null `value` came from a Copy call, is released exactly once, and is not used after this line.
    unsafe { CFRelease(value) };
    capacity
}

fn number_as_i64(value: *const c_void) -> Option<i64> {
    // SAFETY: `value` is a live, non-null CoreFoundation object owned by the caller.
    if unsafe { CFGetTypeID(value) != CFNumberGetTypeID() } {
        return None;
    }
    let mut out = 0_i64;
    // SAFETY: `value` is a CFNumber, and `out` is a valid, aligned i64 that kCFNumberSInt64Type writes into.
    let converted = unsafe { CFNumberGetValue(value, CF_NUMBER_SINT64_TYPE, (&mut out as *mut i64).cast()) };
    (converted != 0).then_some(out)
}

#[cfg(test)]
#[path = "volume_available_capacity_for_important_usage_tests.rs"]
mod tests;
