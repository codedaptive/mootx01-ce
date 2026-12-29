// encode_intake_parity.rs — Rust parity of Swift EncodeIntakeTests.swift.
//
// Dual-Path Intake acceptance line (P3/P4/P6): proves the previously-dark
// semantic-recall lane is now LIT for normally-captured content.
//
// Before this wiring, a capture wrote a LocusKit drawer row only — never
// chunked, never BM25-indexed — so a hybrid recall could only find captured
// content via the Locus structured lane, never the BM25/vector semantic lane.
// These tests provision a GLK estate (which mounts the dedicated encode queue,
// D-B), capture through the mode-aware write verb, and assert the drawer comes
// back via the CORPUS BM25 lane (`CorpusBm25`) — the lane that was dark before:
//
//   • REGULAR: capture returns, await_encode_drain() waits for the encode queue
//     to drain, then recall returns the drawer via CorpusBm25.
//   • IMPATIENT: capture ingests inline, so recall returns the drawer via
//     CorpusBm25 immediately, with NO drain wait.
//
// ── DRAIN ─────────────────────────────────────────────────────────────────
// The Rust drain runs on a background worker, not in the caller.
// CorpusContentEngine::mount_ingest_queue spawns the "corpus-content-drain"
// thread (`mount_ingest_queue_with`, CorpusKit rust/src/content_engine_queue/mount_ingest_queue.rs:15), which runs
// run_content_drain_loop. `await_encode_drain` (rust/src/intake.rs) does not
// pump the queue: it bumps the recall generation, waits for that worker through
// await_ingest_drain_within (content_engine_queue/await_ingest_drain.rs), then publishes the
// vector index. Swift's awaitIngestDrain (CorpusKit
// Sources/CorpusKit/CorpusContentEngine+QueueDrainBarrier.swift) also waits on its queue
// rather than pumping it. After a regular write and await_encode_drain, the
// drawer is BM25-searchable in both ports.
//
// The encode-job payload round-trip + cross-port JSON-shape tests moved to
// CorpusKit alongside the relocated ingest pipeline: the queue + drain +
// IngestJob now live in corpus-kit (corpus_ingest_queue.rs covers the IngestJob
// round-trip and the sourceID/text/capturedAtISO8601 serde-key byte-agreement).
// This GLK parity suite covers the orchestration: mode-aware capture and
// reindex driving the Corpus queue, end-to-end through recall.
//
// The pieces live in encode_intake_parity/; their shared setup is
// encode_intake_parity/support.rs, beside the estate and frame helpers of
// encode_intake_support.rs.

mod caller_instant;
mod centroid_races;
mod drain_lanes;
mod reindex_cap;
mod semantic_recall;
mod support;
mod write_instant;
