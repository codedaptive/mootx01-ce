//! Errors for the kit: `CorpusKitError` and the `CorpusKitResult` alias.

mod corpus_kit_error;
mod corpus_kit_result;
mod shared_store_open_error;

pub use corpus_kit_error::CorpusKitError;
pub use corpus_kit_result::CorpusKitResult;
pub(crate) use shared_store_open_error::shared_store_open_error;
