use serde_json::{json, Value};

use genius_locus_kit::estate_preference_table::JevJudgeSettingState;

pub(super) fn state_json(state: &JevJudgeSettingState) -> Value {
    json!({"judge": state.judge, "origin": state.origin, "key_set": state.key_set})
}
