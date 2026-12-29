//! Durable standalone sync initialization and same-storage-instance side-schema binding.
//! Durable state survives disable and reopen. Runtime binding is instance-specific: expunge
//! requires completed public initialization. Inbound retry replay can use an initializing
//! binding after public schema registration, but an unresolved durable intent still refuses.

mod bind;
mod binding;
mod corpus_sync_engine_initialization_state;
mod corpus_sync_engine_kind;
mod corpus_sync_engine_state_store;
mod entry;
mod initialized_engines_in;
mod operational;
mod registry;
mod retire_chunk_keys_in;
mod states_in;

pub(crate) use bind::bind;
pub(crate) use binding::Binding;
pub use corpus_sync_engine_initialization_state::CorpusSyncEngineInitializationState;
pub use corpus_sync_engine_kind::CorpusSyncEngineKind;
pub use corpus_sync_engine_state_store::CorpusSyncEngineStateStore;
use entry::Entry;
pub(crate) use initialized_engines_in::initialized_engines_in;
pub(crate) use operational::operational;
use registry::registry;
pub(crate) use retire_chunk_keys_in::retire_chunk_keys_in;
use states_in::states_in;

const TABLE: &str = "corpus_sync_engine_state";
