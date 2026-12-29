//! `impl Drop for Parent`: close the parent handle.

use windows_sys::Win32::Foundation::CloseHandle;

use super::parent::Parent;

impl Drop for Parent {
    fn drop(&mut self) {
        // SAFETY: self owns this non-null OpenProcess handle and closes it exactly once.
        unsafe { CloseHandle(self.0); }
    }
}
