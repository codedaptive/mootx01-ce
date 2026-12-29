// field_lww_engine_tests.rs
//
// Integration tests for the FederationSyncEngine fieldLevelLWW column-grain
// apply path, exercising the full enqueue → push → pull pipeline.
//
// These tests verify the _fed_sync_meta_cols side table is populated and
// consulted correctly. They complement the unit tests in
// rust/src/federation/tests/field_merge.rs and tombstone_verdict.rs (pure field_lww_merge / tombstone_wins logic).
//
// Test matrix (each piece is a file under field_lww_engine_tests/):
//   column_merge.rs
//   1. disjoint_columns_both_survive_after_sync — two peers exchange disjoint
//      columns; after bidirectional sync both replicas have both columns.
//   2. same_column_newer_inbound_wins — same column, peer B's later write wins.
//   3. same_column_stale_inbound_does_not_overwrite_newer_local — peer B has a
//      newer version; peer A's stale resend must not overwrite it.
//   tombstone.rs
//   4. tombstone_loses_when_column_newer_than_delete — a delete whose HLC is
//      older than a local column edit must not remove the row (edit-beats-delete).
//   5. tombstone_wins_when_delete_hlc_ge_all_columns — a delete whose HLC is
//      >= all local column HLCs must hard-delete the row.
//   real_magnitude.rs
//   6. same_column_real_magnitude_newer_inbound_wins — test 2 at physical times
//      above the 40-bit packed-HLC ceiling.
//   7. same_column_real_magnitude_stale_inbound_does_not_overwrite_newer_local —
//      test 3's shape at that magnitude, with pull order reversed from HLC order.

mod support;
mod column_merge;
mod tombstone;
mod real_magnitude;
