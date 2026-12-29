//! `Parent`: the holder's owned parent process handle.

use windows_sys::Win32::Foundation::HANDLE;

/// An owned parent process handle, closed when the holder exits.
pub(crate) struct Parent(pub(super) HANDLE);
