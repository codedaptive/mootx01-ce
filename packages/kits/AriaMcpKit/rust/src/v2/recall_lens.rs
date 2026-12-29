//! Typed v2 recall and lens request foundation.
//!
//! This module holds the request grammar and the selected-estate authority
//! boundary so a direct lower adapter is admitted without a parse/re-render
//! seam.  Its recall paths call the typed `execute_*_recall_typed` executors in
//! `recipe_tools.rs` and never reparse rendered text.

mod admitted_display_rows;
mod decode_signal;
mod execute_composed_recall;
mod execute_connected_recall;
mod execute_distilled_recall;
mod execute_precise_recall;
mod execute_precise_recall_under;
mod execute_scoped_recall;
mod execute_shaped_recall;
mod execute_temporal_recall;
mod execute_vague_recall;
mod execute_walk_recall;
mod grammar;
mod grammar_type;
mod lens_scope_grammars;
mod lens_window_grammars;
mod missing_recall_argument;
mod precise_filter;
mod recall_filter;
mod recall_grammars;
mod recipe_drawers;
mod recipe_nodes;
mod recipe_query;
mod recipe_row;
mod request_positive_integer;
mod request_string;
mod scoped_filter;
mod temporal_bound;
mod tool_names;
mod v2_candidate_from_drawer;
mod v2_composed_recall_data;
mod v2_precise_recall_data;
mod v2_precise_recall_failure;
mod v2_recall_lens_admission;
mod v2_recall_lens_authority;
mod v2_recall_lens_error;
mod v2_recall_lens_lower;
mod v2_recall_lens_operation;
mod v2_recall_lens_operation_impl;
mod v2_recall_lens_request;
mod v2_recall_lens_request_decode;
mod v2_recall_lens_request_impl;
mod v2_recall_lens_result;
mod v2_recall_lens_service;
mod v2_recall_lens_service_impl;
mod v2_recall_lens_service_new;
mod v2_recall_lens_value;
mod v2_recipe_recall_data;
#[cfg(test)]
mod execute_precise_recall_under_tests;
#[cfg(test)]
mod temporal_bound_tests;

pub use execute_composed_recall::execute_composed_recall;
pub use execute_connected_recall::execute_connected_recall;
pub use execute_distilled_recall::execute_distilled_recall;
pub use execute_precise_recall::execute_precise_recall;
pub use execute_precise_recall_under::execute_precise_recall_under;
pub use execute_scoped_recall::execute_scoped_recall;
pub use execute_shaped_recall::execute_shaped_recall;
pub use execute_temporal_recall::execute_temporal_recall;
pub use execute_vague_recall::execute_vague_recall;
pub use execute_walk_recall::execute_walk_recall;
pub(crate) use scoped_filter::scoped_filter;
pub use tool_names::{LIST_LENSES_TOOL, LIST_RECIPES_TOOL, RECALL_PRECISE_TOOL};
pub use v2_candidate_from_drawer::v2_candidate_from_drawer;
pub use v2_composed_recall_data::V2ComposedRecallData;
pub use v2_precise_recall_data::V2PreciseRecallData;
pub use v2_precise_recall_failure::V2PreciseRecallFailure;
pub use v2_recall_lens_admission::V2RecallLensAdmission;
pub use v2_recall_lens_authority::V2RecallLensAuthority;
pub use v2_recall_lens_error::V2RecallLensError;
pub use v2_recall_lens_lower::V2RecallLensLower;
pub use v2_recall_lens_operation::V2RecallLensOperation;
pub use v2_recall_lens_request::V2RecallLensRequest;
pub use v2_recall_lens_result::V2RecallLensResult;
pub use v2_recall_lens_service::V2RecallLensService;
pub use v2_recall_lens_value::V2RecallLensValue;
pub use v2_recipe_recall_data::V2RecipeRecallData;

pub use super::v2_row_span_text::{v2_row_span_text, V2_SPAN_TEXT_WORD_CAP};
