// codechi:test zut
use super::*;
use crate::process_policy::EngineRefusalRule;
use crate::ModelHostError;

#[test]
fn engine_refused_by_rule_follows_the_rule_it_is_given() {
    let rows = [
        ("wait", EngineRefusalRule::Wait, Some(ModelHostError::EngineRefused {
            model: "m".into(), reason: LOAD_STOPPED_BY_REFUSAL_RULE.into(),
        })),
        ("fallback", EngineRefusalRule::FallBack, None),
    ];
    for (name, rule, expected) in rows {
        assert_eq!(engine_refused_by_rule("m", rule), expected, "{name}");
    }
}
