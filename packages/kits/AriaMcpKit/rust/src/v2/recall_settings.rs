//! The two server recall settings as MCP tools.
//!
//! Each GeniusLocusKit `RecallSettings` value has a status and a set tool, on
//! the monitoring pattern (`moot_monitoring_status` / `moot_monitoring_set`):
//!
//! - `moot_recall_effort_status` / `moot_recall_candidate_pick_status` take no
//!   argument and report the value in force, plus what the served estate's
//!   preferences table holds when that differs. They are pure reads (effect `read`, the frozen read
//!   set), so a frozen serve answers them.
//! - `moot_recall_effort_set` / `moot_recall_candidate_pick_set` take one
//!   required argument, write it to the estate's preferences table and the
//!   running coordinator (`set_recall_effort` / `set_candidate_pick`), then
//!   read the setting back and reply with `V2SettingSetConfirmation`'s
//!   `effort` / `candidate_pick` (the origin, and what the table holds when it
//!   differs; never the value the call sent). They are mutations
//!   (`tool_mutation_inventory`): a frozen serve refuses them, so a frozen
//!   benchmark serve takes the setting from `mootx01 recall-effort` /
//!   `mootx01 candidate-pick` before it starts.
//!
//! The settings are server-wide: every recall's cross-encoder stage reads them,
//! and no recall tool argument carries them. A value outside the set is an
//! invalid argument (the allowed values listed); a coordinator with no
//! installed estate, or a write the table refused, is an operational refusal,
//! never a reported success.

mod execute_set;
mod execute_status;
mod lock_coordinator;
mod reading;
mod reading_impl;
mod tool_names;
mod v2_recall_setting;
mod v2_recall_setting_impl;
mod v2_recall_setting_set_request;
mod v2_recall_setting_set_request_impl;
mod v2_recall_setting_status_request;
mod v2_recall_setting_status_request_impl;

pub use execute_set::execute_set;
pub use execute_status::execute_status;
pub use tool_names::{
    RECALL_CANDIDATE_PICK_SET_TOOL, RECALL_CANDIDATE_PICK_STATUS_TOOL, RECALL_EFFORT_SET_TOOL,
    RECALL_EFFORT_STATUS_TOOL,
};
pub use v2_recall_setting::V2RecallSetting;
pub use v2_recall_setting_set_request::V2RecallSettingSetRequest;
pub use v2_recall_setting_status_request::V2RecallSettingStatusRequest;
