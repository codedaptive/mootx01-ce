//! Which material a first-party recall may include.

/// Which material a first-party recall may include.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstPartyRecallExportability {
    /// No exportability restriction: the ordinary no-grant behaviour.
    Any,
    /// Recall may include only material explicitly marked exportable.
    ExportableOnly,
}
