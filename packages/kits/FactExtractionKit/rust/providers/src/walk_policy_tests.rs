// codechi:test rit
use super::*;

#[test]
fn walk_policy_process_reads_the_process_state() {
    process_policy::set_engine_refusal_rule(EngineRefusalRule::Wait);
    let waiting = WalkPolicy::process().rule;
    process_policy::set_engine_refusal_rule(EngineRefusalRule::FallBack);
    let policy = WalkPolicy::process();
    assert_eq!(waiting, EngineRefusalRule::Wait);
    assert_eq!(policy.rule, EngineRefusalRule::FallBack);
    assert!(!(policy.refused_in_process)());
    assert_eq!(policy.refused_in_process as usize, process_policy::engine_refused_in_process as usize);
    assert_eq!(policy.note_refusal as usize, process_policy::note_engine_refusal as usize);
}
