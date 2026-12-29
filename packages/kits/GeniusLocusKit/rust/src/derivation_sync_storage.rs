//! Source-aware outbound storage boundary. Install the same wrapper as engine
//! storage and manifest.outbound_authorizer; cached outbox payloads are rechecked.
//! Observer authorization errors withhold changes and report failures, never deny.
//! Failed retraction scans retry per stream with capped backoff; when the stream
//! ends, each source still pending is reported once as `RetractionAbandoned`.
//! Panics end only their stream; abandonment reporting is best-effort if its reporter panics.

use persistence_kit::Storage;
use std::sync::Arc;

mod construct;
mod derivation_sync_failure;
mod derived_observer;
mod derived_row_store;
mod derived_tables;
mod derived_transaction;
mod failure_reporter;
mod observer_entry;
mod observer_registry;
mod outbound_authorization;
mod pending_retraction;
mod retractions;
mod source_access;
mod source_drawers;
mod source_eligible;
mod source_id;
mod storage;
mod sync_helpers;

#[cfg(test)]
mod skip_corrupt_forward_tests;
#[cfg(test)]
mod sync_helpers_tests;

pub use derivation_sync_failure::DerivationSyncFailure;
pub use derived_tables::DERIVED_TABLES;
pub use failure_reporter::FailureReporter;
pub use source_access::SourceAccess;
use derived_observer::DerivedObserver;
use derived_row_store::DerivedRowStore;
use derived_transaction::DerivedTransaction;
use observer_entry::ObserverEntry;
use observer_registry::register_observer;
use pending_retraction::PendingRetraction;

struct Inner { base: Arc<dyn Storage>, access: Arc<SourceAccess>, reporter: Arc<FailureReporter> }
/// Gates derived sync rows using their source drawer's current visibility and access.
#[derive(Clone)]
pub struct DerivationSyncStorage { inner: Arc<Inner> }
