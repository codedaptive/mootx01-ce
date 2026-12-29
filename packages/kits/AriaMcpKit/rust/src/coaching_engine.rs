//! CoachingEngine: the coaching-hint table for non-error tool results.
//!
//! `hint` picks one of eleven `hint:` lines for a finished tool call, to guide
//! the AI client toward better usage patterns. The first matching trigger
//! wins; the rest are skipped. Nothing calls `hint` in either port (the Swift
//! twin is `CoachingEngine.swift`), so no reply carries these hints;
//! `ARIA_MCP_INTERFACE.md` (BUG K-183, K-184) records that its fact and
//! connection triggers never fire.
//!
//! # Trigger table
//!
//! 1.  `long_query`          — moot_memory_search with query > 200 chars
//! 2.  `no_results_search`   — moot_memory_search returns "found 0 candidate memories"
//! 3.  `filed_memory`        — moot_file_memory success — prompt to confirm
//! 4.  `empty_estate_status` — moot_estate_status with "drawers: 0"
//! 5.  `journal_empty`       — moot_read_journal returns "0 entry(s)"
//! 6.  `connection_empty`    — moot_connection_search returns "found 0 outgoing"
//! 7.  `facts_empty`         — moot_fact_search returns "found 0 facts" and no query
//! 8.  `many_facts`          — moot_fact_timeline returns ≥20 facts
//! 9.  `connection_map_empty` — moot_connection_map returns "found 0 incoming"
//! 10. `tunnel_graph_lens`   — moot_lens_keystones / moot_lens_constellation
//!                             returns "0 result" — names missing tunnel edges,
//!                             never claims "0 memories"
//! 11. `generic_lens`        — any other moot_lens_* tool returns "0 result"

mod hint;

pub use hint::hint;
