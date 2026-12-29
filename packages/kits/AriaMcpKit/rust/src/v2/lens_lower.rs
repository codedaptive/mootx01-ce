//! Direct lower-kit adapter for selected v2 lens operations.
//!
//! This module consumes the selected-estate admission issued by
//! `V2RecallLensAuthority`, invokes the CognitionKit engines directly, and
//! projects their typed results into compact rows.  It never reparses
//! rendered text.

mod anticipate;
mod apriori;
mod associations;
mod bias;
mod call_event_window;
mod cohesion;
mod comparison_handle;
mod complexity;
mod concepts;
mod constellation;
mod content_kind;
mod contradiction;
mod coordinator_recall_lens_lower;
mod coordinator_recall_lens_lower_new;
mod coordinator_recall_lens_lower_v2_recall_lens_lower;
mod divergence;
mod drawer_fill;
mod drawer_fill_type;
mod drift;
mod formal_attribute_value;
mod free_association;
mod json_value;
mod keystone_fill;
mod keystones;
mod latent_themes;
mod limits;
mod moment;
mod node_motion;
mod one_row;
mod optional_string;
mod overlap;
mod parse_iso8601_millis;
mod partial_cue;
mod positive_limit;
mod precedence;
mod project_data;
mod project_lens_anticipate;
mod project_lens_apriori;
mod project_lens_associations;
mod project_lens_bias;
mod project_lens_cohesion;
mod project_lens_complexity;
mod project_lens_concepts;
mod project_lens_constellation;
mod project_lens_contradiction;
mod project_lens_divergence;
mod project_lens_drift;
mod project_lens_free_association;
mod project_lens_keystones;
mod project_lens_latent_themes;
mod project_lens_moment;
mod project_lens_node_motion;
mod project_lens_overlap;
mod project_lens_partial_cue;
mod project_lens_precedence;
mod project_lens_rhythm;
mod project_lens_successors;
mod project_lens_theme_weather;
mod project_lens_trust_synthesis;
mod project_recall_shaped;
mod reference;
mod required_field;
mod required_string;
mod required_uuid;
mod result;
mod rhythm;
mod row;
mod selected_recall_shaped;
mod string_boolean;
mod string_field;
mod string_limit;
mod structured_drawers_by_id;
mod structured_drawers_by_id_in_frame;
mod structured_drawers_by_id_key_in_frame;
mod successors;
mod theme_weather;
mod trust_synthesis;
mod usize_value;
mod v2_recall_lens_error_from_unit;
mod with_maximum_sensitivity;
#[cfg(test)]
mod contradiction_tests;
#[cfg(test)]
mod drawer_fill_tests;
#[cfg(test)]
mod keystone_fill_tests;
#[cfg(test)]
mod keystones_projection_tests;
#[cfg(test)]
mod project_data_tests;
#[cfg(test)]
mod request_argument_tests;
#[cfg(test)]
mod string_boolean_tests;
#[cfg(test)]
mod trust_synthesis_tests;

pub use coordinator_recall_lens_lower::CoordinatorRecallLensLower;
pub use project_data::project_data;

use call_event_window::call_event_window;
use content_kind::content_kind;
use drawer_fill::drawer_fill;
use drawer_fill_type::DrawerFill;
use formal_attribute_value::formal_attribute_value;
use json_value::json_value;
use keystone_fill::keystone_fill;
use limits::{MAXIMUM_WINDOW_MILLIS, RESULT_LIMIT, WALK_LENGTH_LIMIT};
use one_row::one_row;
use optional_string::optional_string;
use parse_iso8601_millis::parse_iso8601_millis;
use positive_limit::positive_limit;
use reference::reference;
use required_field::required_field;
use required_string::required_string;
use required_uuid::required_uuid;
use result::result;
use row::row;
use string_boolean::string_boolean;
use string_field::string_field;
use string_limit::string_limit;
use structured_drawers_by_id::structured_drawers_by_id;
use structured_drawers_by_id_in_frame::structured_drawers_by_id_in_frame;
use structured_drawers_by_id_key_in_frame::structured_drawers_by_id_key_in_frame;
use usize_value::usize_value;
