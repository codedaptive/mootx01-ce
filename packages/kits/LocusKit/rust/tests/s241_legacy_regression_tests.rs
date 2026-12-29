//! Filing regression coverage paired by test name with the Swift port's `S241LegacyRegressionTests.swift`
//! and `S241ProposalFilingTests.swift` (R-14): replay parsing, tombstones, digest freshness, decline history,
//! the fixed actor, validation and the caller clock, on SQLite and InMemory.
//!
//! The tests live under `s241_legacy_regression_tests/`, one file per behaviour, with the
//! Swift-named twins under `legacy_regression_twins/`; `support.rs` holds the fixture,
//! request builders and edge seeding they share.

mod support;
mod replay_marker;
mod tombstones;
mod decline_history;
mod validation;
mod observer_clock;
mod legacy_regression_twins;
