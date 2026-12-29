//! Dispatch-surface integration tests — 5-tier AI-client interface.
//!
//! Tests the selected v2 catalog. The 93-tool total and the exact name set are
//! pinned in `dispatch_tests/tools_list.rs` (vault on, the default); the 86-tool vault-off
//! total is pinned there by `v2_catalog_with_vault_off_excludes_vault_tools`.
//! Exercises dispatch routing, argument validation, and result shapes through
//! the full stack using an in-memory estate. One success path + one
//! error/validation path per tool group.
//!
//! # Result shape conventions
//!
//! Success results: isError == false, content[0].text contains expected fragment.
//! Tool-level refusals (expected errors): isError == true, content[0].text carries
//! the message. These use the isError path, not transport faults (Err(JSONRPCError)).
//! Out-of-band faults (bad estateID, missing required args): Err(JSONRPCError).

mod support;
mod support_cue;
mod tools_list;
mod reclassify_fdc;
mod reclassify_fdc_apply;
mod file_memory;
mod memory_search;
mod memory_search_ordering;
mod memory_get;
mod memory_mutations;
mod connections;
mod connection_lifecycle;
mod knowledge_graph;
mod journal;
mod estate;
mod federation;
mod vault_job;
mod migration;
mod migration_discard;
mod lens_partial_cue_mode;
mod lens_partial_cue_rows;
mod lens_partial_cue_markers;
mod lens_apriori;
mod file_memory_event_time;
mod recall_wing_scoping;
mod clamp_limit;
mod synthesis;
mod connected_recall;
mod connected_recall_walk;
mod connected_recall_vectors;
mod sensitivity_unlock;
mod dream_associates;
mod memory_search_door;
mod refusal_fields;
mod contradiction_order;
mod contradiction_order_millis;
