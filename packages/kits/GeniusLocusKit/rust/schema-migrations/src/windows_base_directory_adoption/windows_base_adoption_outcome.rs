// What one Windows base-directory adoption run did.

use std::path::PathBuf;

/// What one run did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsBaseAdoptionOutcome {
    /// No old base directory, or it holds nothing. Nothing touched.
    NothingToMove,
    /// The named children (file names, in the order they were renamed) now
    /// sit in the new base and no longer at the old one.
    Moved { entries: Vec<String> },
    /// A child's destination already exists. Nothing touched; the operator
    /// decides which copy is the machine's. `legacy` and `current` name the
    /// first colliding pair found.
    Refused { legacy: PathBuf, current: PathBuf },
}
