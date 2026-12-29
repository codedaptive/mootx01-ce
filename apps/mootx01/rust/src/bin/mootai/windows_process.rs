//! `windows_process`: the Windows process calls of the bench, its peak working
//! set and the holder's parent handle. Compiled on Windows only.

#[path = "windows_process/parent.rs"]
mod parent;
#[path = "windows_process/parent_drop.rs"]
mod parent_drop;
#[path = "windows_process/parent_impl.rs"]
mod parent_impl;
#[path = "windows_process/peak_resident_bytes.rs"]
mod peak_resident_bytes;

pub(super) use parent::Parent;
pub(super) use peak_resident_bytes::peak_resident_bytes;
