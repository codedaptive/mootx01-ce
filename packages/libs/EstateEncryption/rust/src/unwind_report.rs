//! What an unwind could not restore.

/// What an unwind could not restore. `failures` is empty when the unwind
/// completed. `kept` lists each path still on disk that holds plaintext: the
/// aside link when it stayed, then each sidelined sibling that did not move back.
pub(crate) struct UnwindReport {
    /// One message per step that failed, each naming its path and the I/O error.
    pub(crate) failures: Vec<String>,
    /// The paths the unwind left on disk, in the order the `SwapFailed` detail names them.
    pub(crate) kept: Vec<String>,
}
