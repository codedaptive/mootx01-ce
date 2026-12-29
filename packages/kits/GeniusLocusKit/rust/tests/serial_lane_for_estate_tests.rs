// serial_lane_for_estate_tests.rs — the standing-signals lane minted per
// estate by `SerialLaneScheduler::for_estate` (the Swift twin is
// Brain/GeniusLocusKit+ensureScheduler.swift `ensureScheduler`), the K-327 stale in-flight sweep for the
// "signals" stream, and the root re-export of `format_iso8601`.
//
// Vectors. Each test name carries its vector id in the list below:
//   1. for_estate_sqlite_builds_lane_at_queue_sibling_with_lease
//   2. for_estate_sqlite_enqueued_signal_job_survives_reminting_from_reopened_coordinator
//   3. for_estate_inmemory_lease_none
//   4. k327_sweep_stale_in_flight_returns_stale_signals_row_to_new
//   5. k327_sweep_stale_in_flight_leaves_row_when_lease_held_by_live_owner
//   6. k327_sweep_stale_in_flight_on_lane_built_with_new_is_noop
//   7. format_iso8601_reexported_from_glk_root
//   8. k327_sweep_stale_in_flight_leaves_row_when_same_estate_sibling_holds_lease
//   9. for_estate_sqlite_unopenable_queue_sqlite_fails_mint
//
// The lane's queue is the estate's queue sibling, read from the estate's own
// configuration (`configuration().queue_sibling("queue.sqlite")`, which is
// `<dir>/<stem>.queue.sqlite`), and its drain lease lives in the same
// directory. Lease liveness is judged against the `now` each call passes, so
// every timestamp here is one fixed epoch value and no wall clock enters an
// assertion. Liveness of a lease holder is a pid check, and these tests hold
// this process's own pid.
//
// Pieces: vectors 1, 2, 3 and 9 in `for_estate`; 4, 5 and 8 in `k327_sweep`;
// 6 in `k327_new_lane`; 7 in `format_iso8601_reexport`; shared setup in
// `support`.

mod for_estate;
mod format_iso8601_reexport;
mod k327_new_lane;
mod k327_sweep;
mod support;
