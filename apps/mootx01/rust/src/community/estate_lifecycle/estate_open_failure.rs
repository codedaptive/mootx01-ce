//! `EstateOpenFailure`: why the estate did not open, and the sentence the
//! contract reports for it.

use genius_locus_kit::estate_format::EstateFormatVersion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateOpenFailure {
    CorruptManifest,
    KeyMismatch,
    EstateLocked,
    AlreadyOpen,
    WalNotEmpty,
    OtherDaemonError,
    EstateIntegrity,
    Storage,
    Unexpected,
    UpgradeRequired { found: Option<EstateFormatVersion> },
    FormatUnsupported,
}

impl EstateOpenFailure {
    pub fn diagnosis(&self) -> &'static str {
        match self {
            Self::CorruptManifest | Self::EstateIntegrity => {
                "The canonical store failed its integrity check; no replacement estate was created."
            }
            Self::KeyMismatch => "The estate encryption key does not match; key custody verification failed.",
            Self::EstateLocked => "The estate is locked by another process.",
            Self::AlreadyOpen => "The estate connection is already open.",
            Self::WalNotEmpty => "The WAL is non-empty after a truncating checkpoint.",
            Self::OtherDaemonError => "An unexpected daemon error prevented the estate from opening.",
            Self::Storage => "The estate storage backend reported an error during open.",
            Self::Unexpected | Self::UpgradeRequired { .. } | Self::FormatUnsupported => {
                "An unexpected error prevented the estate from opening."
            }
        }
    }
}

#[cfg(test)] #[path = "estate_open_failure_tests.rs"] mod tests;
