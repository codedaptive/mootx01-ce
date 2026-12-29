//! The outbound half of the sensitivity ceiling (S-290; LOCUSKIT_SPEC
//! § FACT_SOURCE_REGRADE, both ports): the filter every `observe` subscription
//! on [`SensitivityFilteredStorage`] passes through, the retraction tombstones
//! `retract_and_lower_ceiling` fans out to every live drawers subscription, and
//! the one shared ceiling the observer and both row stores read.
//! The shared-vector readers run `outbound` and `retractionIDs` from
//! `../Tests/Conformance/sensitivity_ceiling_v1.json`.
//! Swift twin: `SensitivityOutboundTests` (Tests/LocusKitTests), paired by name
//! (R-14), except `a_drawers_subscription_ends_when_every_handle_to_its_storage_is_dropped`.
//! That test is Rust-only: the worker holds the storage seam weakly, and dropping
//! the test's storage handles closes the upstream. Swift's forwarding task is
//! cancelled by `onTermination` or ends on upstream completion, not storage drop.
//! The tests in `retraction_id_twins.rs` are the Rust twins of `SensitivityRetractionIDTests`.
//!
//! Most tests drive the wrapper over a test storage whose observer hands each
//! `observe` call an upstream the test feeds and closes, so the exact events
//! and the end of an upstream are under the test's control. The real SQLite
//! tests use the backend's own observer.
//!
//! The tests live under `sensitivity_outbound_tests/`; the scripted upstream, the held rows,
//! the fixtures and the receive helpers they share are in `support.rs`.

mod support;
mod scripted_storage_forwarding;
mod shared_vector;
mod fan_out;
mod subscription_lifetime;
mod ceiling_lowering;
mod ceiling_tombstones;
mod real_sqlite;
mod retraction_id_twins;
