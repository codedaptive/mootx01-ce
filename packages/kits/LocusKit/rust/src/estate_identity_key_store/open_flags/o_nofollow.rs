#[cfg(any(target_os = "macos", target_os = "ios"))]
pub const O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub const O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub const O_NOFOLLOW: i32 = 0o100000;
