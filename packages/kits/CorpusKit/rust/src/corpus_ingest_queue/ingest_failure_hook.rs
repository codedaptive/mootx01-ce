// ingest_failure_hook.rs: `IngestFailureHook`, the test-only ingest failure hook type.

/// Test-only ingest failure hook: returns `Err(())` to simulate a transient
/// ingest failure for the named sourceID, exercising the at-least-once retry.
#[cfg(any(test, feature = "test-seams"))]
pub(crate) type IngestFailureHook = Box<dyn Fn(&str) -> Result<(), ()> + Send + Sync>;
