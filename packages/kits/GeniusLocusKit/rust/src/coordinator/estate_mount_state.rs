//! `EstateMountState`: Lifecycle state for an open estate.

/// Lifecycle state for an open estate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateMountState {
    /// Estate is open and accepting new work.
    Mounted,
    /// Estate has stopped accepting new work but is still open.
    Quiesced,
    /// Estate is finishing in-flight work before quiescing.
    Draining,
    /// Estate is closed. This state is transitional; the handle is removed
    /// from the registry immediately after.
    Unmounted,
}
