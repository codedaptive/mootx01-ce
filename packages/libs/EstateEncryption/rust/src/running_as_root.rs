//! Whether the test process runs as root.

/// Whether the process runs with effective uid 0. Root reads and writes through a
/// chmod 000 or 0300 entry, so a gate that depends on that refusal proves nothing
/// as root. `geteuid` is called directly: this crate takes no libc dependency.
#[cfg(all(test, unix))]
pub(crate) fn running_as_root() -> bool {
    extern "C" {
        fn geteuid() -> u32;
    }
    // SAFETY: geteuid takes no arguments, cannot fail, and touches no memory.
    unsafe { geteuid() == 0 }
}
