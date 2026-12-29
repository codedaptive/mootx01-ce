//! `EOPNOTSUPP`: the operation is not supported on the socket or filesystem.
//! 102 on Darwin, 95 on Linux; any other unix target fails to compile.

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub const EOPNOTSUPP: i32 = 102;

#[cfg(target_os = "linux")]
pub const EOPNOTSUPP: i32 = 95;
