//! V2 coaching engine — section 12.5 trigger detection.
//!
//! Implements the six coaching triggers from ARIA_MCP_INTERFACE.md §12.5 for
//! the v2 surface. Both ports must agree on trigger order, trigger
//! conditions, and hint text.
//!
//! ## Trigger table (§12.5)
//!
//! | Tool                   | Trigger                                         |
//! |------------------------|-------------------------------------------------|
//! | moot_memory_search     | no query, query over 200 chars, or zero results |
//! | moot_file_memory       | content over 4,000 chars or duplicate result    |
//! | moot_erase_memory      | confirmation absent or false                    |
//! | moot_migration_confirm | disqualified branch result                      |
//! | moot_link_memories     | unresolved IDs                                  |
//! | any lens               | zero results                                    |
//!
//! Hints never attach to error results (isError:true). First match wins.
//!
//! ## Implementation note on confirmation/erase
//!
//! The v2 decoder rejects `moot_erase_memory` when `confirmation` is absent
//! or false (returns invalidParams before reaching the coaching path). In
//! practice the confirmation trigger cannot fire on v2 as long as the decoder
//! enforces strict validation. The check is present for spec completeness and
//! will activate if the decoder is ever relaxed.

mod coaching_hint;
mod hint_for_erase;
mod hint_for_file_memory;
mod hint_for_lens_zero_results;
mod hint_for_link_memories;
mod hint_for_memory_search;
mod hint_for_migration_confirm;
mod result_has_empty_results;
mod result_text_contains;

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
//
// These tests call `coaching_hint` directly with synthetic request and result
// values, covering triggers that cannot fire through the v2 dispatcher because
// the decoder rejects the arguments before they reach the coaching path:
//
//   * moot_erase_memory: decoder rejects confirmation:false with invalidParams.
//   * moot_link_memories: a partial-success result with "unresolved" text cannot
//     be produced by the in-memory lower adapter (failure → refusal, not hint).
//   * moot_migration_confirm: "disqualified" text in a success envelope requires
//     live migration state not available in the in-memory estate.
//
// Integration tests in rust/tests/v2_coach_tests.rs cover the full dispatcher
// path for the triggers that ARE reachable there.
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod coaching_hint_memory_tests;
#[cfg(test)]
mod coaching_hint_other_tool_tests;

pub(crate) use coaching_hint::coaching_hint;
