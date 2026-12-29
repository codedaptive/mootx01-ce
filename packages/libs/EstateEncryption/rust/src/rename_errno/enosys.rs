//! `ENOSYS`: the system call does not exist. 78 on Darwin, 38 on Linux; any
//! other unix target fails to compile.

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub const ENOSYS: i32 = 78;
#[cfg(target_os = "linux")]
pub const ENOSYS: i32 = 38;

#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
compile_error!("estate-encryption: declare ENOSYS for this unix target");
