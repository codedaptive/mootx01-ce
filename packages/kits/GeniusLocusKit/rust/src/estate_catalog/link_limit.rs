#[cfg(target_os = "macos")]
pub(super) const LINK_LIMIT: usize = 32;
#[cfg(target_os = "linux")]
pub(super) const LINK_LIMIT: usize = 40;
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) const LINK_LIMIT: usize = 63;
