//! `V2JsonImportLowerError`: why a lower JSON import produced no report.

use super::V2StorageRefusal;

/// Why a lower JSON import produced no report. `InvalidSeed` is the file-decode
/// class — the message names the first offending element — and is the only
/// lower failure whose own text reaches the wire, because it is the caller's
/// file. `Storage` is busy or unavailable storage, rendered with the refusal's
/// code and message. Every other failure (a path that does not resolve,
/// the on-disk byte ceiling, a lineage collision, an estate write fault) is
/// `Unavailable`, so nothing about paths or estate contents can be oracled.
/// `Unavailable` and `Storage` carry the cause, which goes to stderr only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2JsonImportLowerError {
    Unavailable(String),
    InvalidSeed(String),
    Storage { refusal: V2StorageRefusal, cause: String },
}
