//! What an ownership-aware JSON removal did.

use std::path::PathBuf;

/// Outcome of an ownership-aware JSON removal. Both dedupe call
/// sites (install-time skip and uninstall) resolve to this shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonOwnershipOutcome {
    /// No config file, unparseable content, or no entry under the server
    /// name — nothing this installer could safely act on.
    NotPresent,
    /// An entry existed and classified `OursDefault`; removed.
    Removed,
    /// An entry existed but classified `Foreign` — left
    /// untouched. Carries the reason and the config path for reporting.
    RetainedForeign { reason: String, path: PathBuf },
}
