//! Derivation staging store: local immutable result staging and the accepted
//! projection (`DerivationStore`), its error and validator types, and the
//! pieces that stage, read, prepare, restore and commit results.

mod commit;
mod derivation_artifact_validator;
mod derivation_store;
mod derivation_store_error;
mod discard_fault;
mod helpers;
mod prepare;
mod read;
mod read_result;
mod restore;
mod schema;
mod select;
mod stage;
#[cfg(test)]
mod discard_and_missing_pointer_tests;

pub use derivation_artifact_validator::DerivationArtifactValidator;
pub use derivation_store::DerivationStore;
pub use derivation_store_error::DerivationStoreError;
pub(crate) use discard_fault::DiscardFault;
pub(crate) use read_result::read_result;
