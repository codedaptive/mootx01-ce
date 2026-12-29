use super::EngineRefusalRule;

pub fn note_if_waiting(rule: EngineRefusalRule, note_refusal: fn()) -> bool {
    if rule != EngineRefusalRule::Wait {
        return false;
    }
    note_refusal();
    true
}
