//! A lower read failure on a recall operation is a v2 refusal with code
//! `recall_unavailable`, the message "The requested recall or lens operation is
//! unavailable in the selected estate." and `retryable: false` (INTERFACE
//! `moot_recall_shaped` and `moot_recall_composed` Errors, § 16.1; Swift
//! `AriaV2RecallLensService.execute`). Argument validation runs before any
//! estate read, so a bad argument on a failing estate is still the caller's
//! `invalid_argument`: each argument-order test sends the same call to an open
//! estate and then to the same estate closed, and both replies are the same
//! caller refusal. Every test here has a Swift twin of the same name in
//! `Tests/AriaMCPTests/AriaV2RecallLowerFailureRefusalTests.swift`, with the
//! same arguments.
//!
//! Every call goes through the production `Dispatcher` (`tools/call`), as
//! `signal_only_aria_tests.rs` does. Two lower failures are used:
//! - a closed estate: the registry keeps its handle, so the first estate read
//!   fails with no process or I/O fault;
//! - a corrupt walk target (the recipe of CognitionKit's
//!   `declared_read_refusal.rs`): its stored lineage is not UUID text, so only
//!   the connected-recall walk hydration fails.
//!
//! The tests live in `aria_v2_recall_lower_failure_refusal_tests/`: one file per
//! behaviour, with the shared dispatcher call and refusal assertion in `support.rs`.

mod support;

mod argument_order;
mod closed_estate;
mod connected_walk;
