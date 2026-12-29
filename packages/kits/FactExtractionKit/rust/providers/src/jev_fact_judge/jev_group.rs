use super::{JevJudgeGroup, JEV_ACTIONS, JEV_STATES};

/// The group of `template`: actions, states, else fact.
pub fn jev_group(template: &str) -> JevJudgeGroup {
    if JEV_ACTIONS.contains(&template) {
        JevJudgeGroup::Actions
    } else if JEV_STATES.contains(&template) {
        JevJudgeGroup::States
    } else {
        JevJudgeGroup::Fact
    }
}
