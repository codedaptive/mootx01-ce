// codechi:test zut
use std::time::Duration;
use crate::engine_reattempt_due::reattempt_due;

#[test]
fn deadline_contract_reattempt_due_conditions() {
    assert!(reattempt_due(true, false, None));
    assert!(reattempt_due(true, false, Some(Duration::from_secs(60))));
    assert!(reattempt_due(true, false, Some(Duration::from_secs(61))));
    assert!(!reattempt_due(true, true, None));
    assert!(!reattempt_due(false, false, None));
    assert!(!reattempt_due(true, false, Some(Duration::from_secs(59))));
}
