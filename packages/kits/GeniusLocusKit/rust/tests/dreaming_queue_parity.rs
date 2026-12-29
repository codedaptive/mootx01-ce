// dreaming_queue_parity.rs — Rust parity gate for dreaming-queue enqueue-on-recall

//
// Mirrors Swift DreamingQueueTests.swift, including frozen reads that write no
// traces and enqueue no dreaming work. Queue scenarios:
//   1. Non-frozen external-origin recall_scored surfacing ≥ 2 drawers enqueues exactly one
//      dreaming job on stream="dreaming" (the production MCP path).
//   2. Internal-origin recall_scored surfacing ≥ 2 drawers enqueues NOTHING (B-10a).
//   3. External-origin recall_scored surfacing < 2 drawers enqueues no dreaming job (guard fires).
//   4. Stream isolation: the dreaming job is NOT claimed by an encode or signals drain.
//   5. Payload round-trip: the enqueued DreamingItem contains the surfaced drawer ids.
//
// Production path: `EstateCoordinator::recall_scored` with
// `request.origin = RecallOrigin::External` — called by the ARIA v2 memory
// operations for moot_memory_search, moot_recall_precise, moot_recall_shaped.
//
// Queue parity tests use in-memory estates; frozen-read tests use scratch SQLite estates.

mod dreaming_job;
mod enqueue_guard;
mod frozen_reads;
mod support;
