/// The success replies of the five setting writes (`moot_fact_quality_level_set`,
/// `moot_jev_judge_set`, `moot_monitoring_set`, `moot_recall_candidate_pick_set`,
/// `moot_recall_effort_set`): a reply names the origin the server reports and
/// only the state the call did not set itself. `server` is the setting read
/// back after the write, with the keys the status reply uses.
pub struct V2SettingSetConfirmation;
