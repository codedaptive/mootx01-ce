//! VaultKitError — structured error enum for VaultKit.
//!
//! Follows the MOOTx01Error-style pattern: named cases, no raw strings as
//! the only diagnostic. Callers pattern-match; no lossy `unwrap`.

mod locus_kit_failure;
mod open_refusal;
mod vault_kit_error;
mod vault_kit_error_display;
mod vault_kit_error_from_io;
mod vault_kit_error_source;
mod verb_dispatch_failure;

pub(crate) use locus_kit_failure::locus_kit_failure;
pub(crate) use open_refusal::open_refusal;
pub use vault_kit_error::VaultKitError;
pub(crate) use verb_dispatch_failure::verb_dispatch_failure;
