use crate::process_policy::EngineRefusalRule;
use crate::ModelHostError;
use super::LOAD_STOPPED_BY_REFUSAL_RULE;

pub fn engine_refused_by_rule(model: &str, rule: EngineRefusalRule) -> Option<ModelHostError> {
    match rule {
        EngineRefusalRule::Wait =>
            Some(ModelHostError::EngineRefused { model: model.into(), reason: LOAD_STOPPED_BY_REFUSAL_RULE.into() }),
        EngineRefusalRule::FallBack => None,
    }
}
