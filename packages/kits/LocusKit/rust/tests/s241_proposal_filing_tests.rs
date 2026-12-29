//! S-241 atomic contradiction filing, on the aligned request (S-253 Q1-Q7, Q9 A).
//! The decline policy receives `(Option<u8>, String)` history: the tier is `None`
//! for an unknown prefix, and every withdrawn or superseded contradiction on the
//! canonical pair is present, tombstones and raws 4-7 included. The stored label
//! carries the replay identity as its rightmost v1 marker. Test names are the Swift
//! port's (`S241ProposalFilingTests.swift`), so the twins pair by name (R-14). Runs on
//! SQLite and InMemory. `filing_vectors_match_shared_file` reads the cases in
//! `../Tests/Conformance/conflict_proposal_v1.json`.
//!
//! The tests live under `s241_proposal_filing_tests/`, one file per behaviour, except
//! `replay.rs` (stale before replay, and the exact live replay) and
//! `filer_now_and_actor.rs` (the Estate forwarders, the fixed actor and `filed_at`);
//! `support.rs` holds the fixture, the request builders and `stored_label`, which
//! other test files import from this module's path.

mod support;
mod filing_vectors;
mod policy_arguments;
mod decline_history;
mod field_staleness;
mod replay;
mod filer_now_and_actor;
mod legacy_r10;

pub(crate) use support::stored_label;
