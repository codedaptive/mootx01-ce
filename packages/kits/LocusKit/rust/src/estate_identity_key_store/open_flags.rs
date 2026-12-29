mod o_nofollow;
mod o_nonblock;

pub use o_nofollow::O_NOFOLLOW;
pub use o_nonblock::O_NONBLOCK;

#[cfg(not(any(
    target_os = "macos", target_os = "ios",
    all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))
))) ]
compile_error!("identity key custody needs O_NOFOLLOW and O_NONBLOCK values for this Unix target");
