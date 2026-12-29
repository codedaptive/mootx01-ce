//! commands/jev_judge/unreadable.rs — the storage-failure wording `run` and `render` share.

/// A storage failure, worded without the storage's detail, as the MCP tools
/// word it.
pub(super) const UNREADABLE: &str = "the estate preferences could not be read or written";
