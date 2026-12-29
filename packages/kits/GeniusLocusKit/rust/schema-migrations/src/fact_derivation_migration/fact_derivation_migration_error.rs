//! Errors the 1.10 → 1.11 derivation schema capsule raises.

use genius_locus_kit::estate_format::EstateFormatVersion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactDerivationMigrationError {
    UnsupportedFormat(Option<EstateFormatVersion>),
    Storage(String),
    IncompleteSchema,
}
