// hydrate_parity.rs — GLK hydrate round-trip conformance tests (Rust port).
//
// Contract: mirrors HydrateRoundTripTests.swift in the Swift test suite.
//
// Two tests:
//   1. hydrate_round_trip_drawers_and_kg_facts
//      Build a non-trivial GLK estate in-memory (drawers + KGFacts).
//      Flush to SQLite via glk_flush. Open a FRESH in-memory GLK estate
//      hydrating from SQLite. Assert logical equivalence — same drawer
//      count, same contents, same KGFact triples.
//
//   2. hydrate_round_trip_matrix_tier_equivalence
//      After hydration, assert that the MatrixTier's live_row_count matches,
//      last_hlc is non-zero, and temporal_watermark_hlc is non-zero.
//      A zero temporal_watermark_hlc means rebuild_temporal did NOT run —
//      a correctness bug in full_rebuild ordering.
//
// SQLite files are written to /tmp with unique names and cleaned up after
// each test via a Drop guard.
//
// HLC round-trip through SQLite: the Rust audit table stores HLC across three separate INTEGER columns
// (physical_time, logical_count, node_id) in addition to the packed ordering key, so
// decode_audit reconstructs the full-precision HLC from those three columns rather than
// from the lossy packed field. This means HLC values survive the SQLite→InMemory path
// without any truncation in the Rust port.
//
// Contrast with Swift: the Swift audit table stores only the packed HLC (8 bytes, low
// 40 bits of physical_time + 16-bit logical + 8-bit node_id) so exact full-precision
// equality cannot be asserted for wall-clock 2026 timestamps in the Swift suite. The
// Rust port stores the three fields separately, so the Rust suite CAN assert full
// exact equality — and does so in Test 2.
//
// Test 2 (hydrate_round_trip_matrix_tier_equivalence) asserts:
//   hydrated_tier.last_hlc == source_tier.last_hlc  (exact, full-precision equality)
// Test 1 asserts structural equivalence (counts + content sets), which is the correct
// contract for that test's §9 recall equivalence scope.
//
// Pieces: Test 1 in `drawers_and_kg_facts`, Test 2 in `matrix_tier`, shared
// setup in `support`.

mod drawers_and_kg_facts;
mod matrix_tier;
mod support;
