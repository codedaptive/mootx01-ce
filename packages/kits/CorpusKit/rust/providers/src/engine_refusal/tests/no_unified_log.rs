// codechi:test zut
use crate::engine_refusal::no_unified_log::no_unified_log;

#[test]
fn no_unified_log_answers_unreadable() {
    assert!(no_unified_log("mootx01-engine-canary-123-456-0").is_err());
}
