//! `impl Parent`: open the parent and check whether it has exited, with
//! `creation_time`, the helper only `open` uses.

use windows_sys::Win32::Foundation::{FILETIME, FALSE, HANDLE, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, OpenProcess,
    WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE};

use super::parent::Parent;

impl Parent {
    /// Returns None for a missing/inaccessible parent, unavailable creation times,
    /// or a reused pid, so the holder exits successfully without running a pass.
    pub(crate) fn open(pid: Option<u32>) -> Option<Self> {
        // SAFETY: OpenProcess accepts a pid and access flags and returns null on failure.
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid?) };
        if handle.is_null() { return None; }
        let parent = Self(handle);
        // SAFETY: GetCurrentProcess has no preconditions; its pseudo-handle is not owned.
        let current = unsafe { GetCurrentProcess() };
        if creation_time(parent.0)? > creation_time(current)? { return None; }
        Some(parent)
    }

    /// Whether the opened parent is gone, without waiting; an error also counts as gone.
    pub(crate) fn has_exited(&self) -> bool {
        // SAFETY: self owns a live handle opened with PROCESS_SYNCHRONIZE.
        unsafe { WaitForSingleObject(self.0, 0) != WAIT_TIMEOUT }
    }
}

/// The process creation time as unsigned FILETIME ticks, for pid-reuse detection.
fn creation_time(process: HANDLE) -> Option<u64> {
    let mut times = [FILETIME::default(); 4];
    let [created, exited, kernel, user] = &mut times;
    // SAFETY: process is an opened query handle or the current-process pseudo-handle;
    // all four output pointers refer to distinct writable FILETIME values.
    if unsafe { GetProcessTimes(process, created, exited, kernel, user) } == 0 { return None; }
    Some((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
}
