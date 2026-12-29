//! ARIA v2 contract foundation.
//!
//! The selected surface exports this foundation unconditionally — the v2
//! path is the only dispatch path the running server takes; there is no
//! feature flag gating it.

pub mod call_chain;
pub mod caller_binding;
pub(crate) mod report_withheld;
pub(crate) mod estate_for;
pub(crate) mod fetch;
pub(crate) mod chest_diversity;
pub(crate) mod event_window;
pub(crate) mod room_names;
pub mod chain_registry;
pub mod coach;
pub mod codec;
pub mod capability_digest;
pub mod catalog;
pub mod cognition_catalog;
pub mod composed_recall_arguments;
pub mod contradictions;
pub mod recall_lens;
pub mod core_memory;
pub mod data_mobility;
pub mod data_mobility_lower;
pub mod dream;
pub mod estate_diagnostics;
pub mod estate_diagnostics_provider;
pub mod estate_memory;
pub mod help;
pub mod monitoring_set;
pub mod recall_settings;
pub mod jev_judge;
pub mod fact_quality_level;
pub mod memory_list;
pub mod memory_list_snapshot_provider;
pub mod memory_mutations;
pub mod memory_user_only_gate;
pub(crate) mod resolve_confirmable;
pub mod v2_resolved_memory;
pub mod knowledge_journal;
pub mod lens_lower;
pub mod operation;
pub mod read_under_grant_audit;
pub mod orchestration;
pub mod orchestration_lower;
pub mod registry;
pub mod render;
pub mod similar_recall;
pub mod transcript_recall;
pub mod trusted_user;
pub mod user_only_refusal;
pub mod write_confirmation;
pub mod write_read_under_grant;
pub(crate) mod jsonrpc_internal;
mod v2_row_span_text;
mod v2_span_text_word_cap;
mod tunnel_kind_wire;
