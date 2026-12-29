// content_ingest_failure_hook.rs: `ContentIngestFailureHook`, the test-only drain failure-injection hook.

use crate::error::CorpusKitError;

/// Test-only drain failure-injection hook. Called with the content ID before
/// each index attempt; the `Err` it returns is treated exactly like the error
/// the real index work would have raised (so a test can inject a busy store
/// with `StoreUnavailable("...DatabaseBusy...")`, or any other failure).
pub type ContentIngestFailureHook = Box<dyn Fn(&str) -> Result<(), CorpusKitError> + Send + Sync>;
