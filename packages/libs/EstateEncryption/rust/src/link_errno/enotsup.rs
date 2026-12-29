//! `ENOTSUP`: the operation is not supported. 45 on Darwin, 95 on Linux; any
//! other unix target fails to compile.

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub const ENOTSUP: i32 = 45;

#[cfg(target_os = "linux")]
pub const ENOTSUP: i32 = 95;
