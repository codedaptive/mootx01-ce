//! V2 coaching engine gate tests — §12.5 trigger coverage.
//!
//! ## Gate criterion
//!
//! Tests that assert a hint IS present in a success result discriminate on
//! whether `coach/coaching_hint.rs` is wired into the dispatcher choke point.
//!
//! ## Coverage
//!
//! T1. moot_memory_search long query (>200 Unicode scalars) → hint in result.
//! T2. moot_memory_search zero results on fresh estate → hint in result.
//! T3. moot_file_memory content over 4,000 chars → hint in result.
//! T4. moot_recall_precise zero results on fresh estate → hint in result.
//! T5. isError carries no hint — error result has no "hint" key;
//!     paired with a triggering success result that DOES have the key.
//! T6. First-match-wins: long query on fresh estate → long-query hint, not
//!     zero-results hint (only one hint fires per call).
//! T7. Hint precedes coaching block: when both fire on the same call, the
//!     "hint:" line appears BEFORE the periodic coaching block in content[0].text.
//! T8. 512-scalar body clamp: body text clamped to 512 scalars; hint line
//!     appended AFTER the clamped body and is itself not clamped.
//!
//! The tests live in `v2_coach_tests/`; `support.rs` holds the dispatcher, the
//! `tools/call` helper and the reply readers.

mod support;
mod trigger_hints;
mod hint_rules;
mod render_order;
