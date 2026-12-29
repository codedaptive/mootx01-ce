//! `setup_control_enabled`: whether `mootx01 serve` starts the manager lane's
//! setup-control port on this platform.

/// True off the Mac. `mootx01 manager-lane setup` opens the setup window on
/// Windows and Linux only, through the setup-control port; the Mac keeps the
/// signed app as the window's only opener, so no port is started there
/// (S-547 item 6). `is_macos` is `cfg!(target_os = "macos")` in production.
pub fn setup_control_enabled(is_macos: bool) -> bool {
    !is_macos
}

#[cfg(test)]
#[path = "setup_control_enabled_tests.rs"]
mod tests;
