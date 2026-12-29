// corpus_drop.rs: `impl Drop for Corpus`, the drain-worker safety net for a host that never calls
// `drop_ingest_queue`.

use super::*;

/// Stop the drain workers when a `Corpus` is dropped.
///
/// This handles the case where the orchestrator (GeniusLocusKit / the ARIA MCP
/// host) does not call `drop_ingest_queue()` explicitly before releasing the
/// corpus reference. In production the orchestrator does call it during
/// `close_estate`; the `Drop` impl is the safety net for edge cases (tests that
/// do not tear down cleanly, early returns, etc.).
///
/// It stops the workers but does not guarantee they have exited: a release
/// that lands mid-pass, on a worker itself, cannot wait for that worker, so the
/// pass finishes first, the worker releases the queue when the pass ends, and
/// it releases the lease when its loop exits. Only an explicit `drop_ingest_queue()` guarantees
/// the exit; a host that needs the estate file closed calls it.
///
/// `drop_ingest_queue` is idempotent: calling it on a corpus that was never
/// mounted, or one that was already explicitly dropped, is a no-op.
impl Drop for Corpus {
    fn drop(&mut self) {
        self.drop_ingest_queue();
    }
}
