#[cfg(any(target_os = "macos", target_os = "ios"))]
pub const O_NONBLOCK: i32 = 0x0004;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
pub const O_NONBLOCK: i32 = 0o4000;
