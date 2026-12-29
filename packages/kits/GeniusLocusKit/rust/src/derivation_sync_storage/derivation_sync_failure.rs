// derivation_sync_storage/derivation_sync_failure.rs — DerivationSyncFailure, one observer failure.

use persistence_kit::StorageEvent;

/// An observer failure, with `detail` carrying the error's `Display` text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivationSyncFailure {
    /// The authorizer failed on an insert/update; the change was withheld, never retracted.
    AuthorizerError { table: String, row_key: Option<uuid::Uuid>, event: StorageEvent, detail: String },
    /// A source-indexed retraction scan failed and was queued for retry; attempts start at one.
    RetractionLookupFailed { table: String, source_id: String, attempt: u32, detail: String },
    /// The stream ended with this source still pending, so its retractions never reached the
    /// stream; `attempts` counts the source's failed scans. Reported once per pending source.
    RetractionAbandoned { table: String, source_id: String, attempts: u32 },
}
