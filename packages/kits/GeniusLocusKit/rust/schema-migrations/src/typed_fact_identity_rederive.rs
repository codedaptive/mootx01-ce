//! Re-derives the typed fact results filed under the retired typed work key
//! revision `fact-catalog-v1:<digest>:qualified-exclusions-v3`. The current
//! revision is `FactDerivationAdapter::typed_target_policy_revision()`.
//!
//! The current key names
//! no accepted result for such a source, so fact coverage already counts it as
//! not current; what keeps it from re-deriving is operational bit 28
//! (`DrawerFeatureFlags::FACTS_EXTRACTED`), which takes the source out of the
//! extraction debt. This pass clears bit 28 on exactly those sources, so the
//! fact-extraction duty extracts them again and files the result under the
//! current key. It writes nothing else: no fact, no derivation row, no
//! acceptance pointer. The retired results stay as recorded history.
//!
//! A source is marked only when all of these hold:
//! - an acceptance pointer names a typed fact result (task `fact-extraction`,
//!   recipe `canonical-shaped-grounded-v1`, the shape catalog) under the
//!   retired revision with the current shape catalog digest;
//! - that result's source revision is the drawer's current one (content digest
//!   and content kind), so it was the source's current publication; the
//!   drawer is found by either spelling of the source id, and bit 28 is
//!   cleared on the row as stored;
//! - no acceptance pointer under the current revision names a stored result
//!   for the same source revision, under any spelling of its source id (a
//!   result received from a peer, or a re-extraction filed under the
//!   drawer's stored id, already made it current);
//! - the result is complete (`complete_with_results` or `complete_empty`). The
//!   duty's checkpoint for such a source ended `Completed` or `CompletedEmpty`,
//!   which it restarts as new work once bit 28 is clear
//!   (`rust/src/brain/fact_extraction_workflow/fact_extraction_batch_work/run_sources.rs`,
//!   the checkpoint load). An accepted partial publication is left: its
//!   checkpoint is still partial work the duty resumes or defers at its
//!   partial-pass bound, and clearing bit 28 would not make it re-derive;
//! - bit 28 is set and bit 29 (`FACTS_REJECTED`) is clear. A clear bit 28 is
//!   already owed; a rejected source is settled for its recipe and is left so.
//!
//! Idempotent: a second pass finds every such source with bit 28 clear, or
//! re-extracted under the current revision, and writes nothing. Runs on every
//! `mootx01 upgrade`, in the derivation quality rank step.

mod rederive_retired_typed_fact_results;
mod retired_typed_target_policy_revision;
mod typed_fact_rederive_error;
mod typed_fact_rederive_report;

pub use rederive_retired_typed_fact_results::rederive_retired_typed_fact_results;
pub use retired_typed_target_policy_revision::retired_typed_target_policy_revision;
pub use typed_fact_rederive_error::TypedFactRederiveError;
pub use typed_fact_rederive_report::TypedFactRederiveReport;
