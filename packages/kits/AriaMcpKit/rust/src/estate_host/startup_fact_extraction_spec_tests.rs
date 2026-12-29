// codechi:test zut
use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::brain::scheduler::api::SignalTrigger;

use super::startup_fact_extraction_spec::startup_fact_extraction_spec;

#[test]
fn startup_fact_extraction_spec_rows() {
    assert!(startup_fact_extraction_spec(None, 120).is_none());

    let signal: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> = Arc::new(|| Ok(0));
    let spec = startup_fact_extraction_spec(Some(signal), 120).expect("a signal builds a spec");
    assert_eq!(spec.name, "fact-extraction");
    match spec.trigger {
        SignalTrigger::Interval { seconds } => assert_eq!(seconds, Duration::from_secs(120)),
        _ => panic!("trigger is not an interval"),
    }
    assert_eq!(spec.freshness_target, Duration::from_secs(240));
}
