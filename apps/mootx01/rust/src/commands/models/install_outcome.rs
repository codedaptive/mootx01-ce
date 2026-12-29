//! commands/models/install_outcome.rs — one package's result, and the line it prints.

use std::path::PathBuf;

/// One package's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallOutcome {
    Installed { id: String, directory: PathBuf, weights_id: String },
    Unchanged { id: String },
    Skipped { id: String, reason: String },
    Refused { id: String, reason: String },
}

impl InstallOutcome {
    /// The line `models install` and `upgrade` print for it (Swift's lines).
    pub fn line(&self) -> String {
        match self {
            Self::Installed { id, directory, weights_id } =>
                format!("✓ {id}: installed at {} (weights {weights_id})", directory.display()),
            Self::Unchanged { id } => format!("✓ {id}: already installed from the same tarball"),
            Self::Skipped { id, reason } => format!("- {id}: skipped, {reason}"),
            Self::Refused { id, reason } => format!("✗ {id}: refused, {reason}"),
        }
    }
    pub fn succeeded(&self) -> bool { !matches!(self, Self::Refused { .. }) }
}
