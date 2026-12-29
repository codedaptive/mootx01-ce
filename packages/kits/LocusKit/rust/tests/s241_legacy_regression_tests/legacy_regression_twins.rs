//! Twins of the Swift suites' tests under their Swift names (R-14), on SQLite and InMemory.
//! Each request is the Swift fixture's: tier 2, the renewal `tier2:negation_asymmetry@1` as
//! its own label, and the Swift replay identities. The tests live under
//! `legacy_regression_twins/`, one file per behaviour; `support.rs` holds the request
//! builder, drawer edit, seeding and recording policies they share.

mod support;
mod stale_after_analysis;
mod replay_settle;
mod filer_actor;
mod decline_history;
