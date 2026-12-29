//! The four recall-setting tool names. They share one file because they are
//! one family: the status and set tool of each of the two settings.

/// Reports the recall effort level in force.
pub const RECALL_EFFORT_STATUS_TOOL: &str = "moot_recall_effort_status";
/// Sets the recall effort level.
pub const RECALL_EFFORT_SET_TOOL: &str = "moot_recall_effort_set";
/// Reports the cross-encoder candidate pick in force.
pub const RECALL_CANDIDATE_PICK_STATUS_TOOL: &str = "moot_recall_candidate_pick_status";
/// Sets the cross-encoder candidate pick.
pub const RECALL_CANDIDATE_PICK_SET_TOOL: &str = "moot_recall_candidate_pick_set";
