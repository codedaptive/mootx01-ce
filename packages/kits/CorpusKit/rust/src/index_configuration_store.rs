// index_configuration_store.rs: the module index of the standalone passage-policy store.
//! Standalone-only authority for the passage-window policy bound to one
//! CorpusKit database. This module is absent unless the `standalone-passages`
//! feature is enabled; GLK/MOOTx01 does not enable it.

mod corpus_index_configuration_store;
mod is_token_windows_fingerprint;
mod passage_policy_constants;
mod policy_fingerprint;

pub use corpus_index_configuration_store::CorpusIndexConfigurationStore;
pub use is_token_windows_fingerprint::is_token_windows_fingerprint;
pub use passage_policy_constants::{PASSAGE_POLICY_VERSION, PASSAGE_TOKENIZER_ID};
pub use policy_fingerprint::policy_fingerprint;
