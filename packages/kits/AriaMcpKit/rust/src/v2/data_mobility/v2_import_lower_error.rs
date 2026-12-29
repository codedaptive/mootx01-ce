//! `V2ImportLowerError`: why a lower palace or vault import produced no report.

use super::V2StorageRefusal;

/// Why a lower palace or vault import produced no report. `Storage` is busy or
/// unavailable storage, read from the VaultKit failure's storage class and
/// rendered with the refusal's code and message. Every other failure is
/// `Unavailable`, so nothing about paths or estate contents can be oracled.
/// Both carry the cause, which goes to stderr only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2ImportLowerError {
    Unavailable(String),
    Storage { refusal: V2StorageRefusal, cause: String },
}
