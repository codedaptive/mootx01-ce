// codechi:test zut
use std::sync::Arc;

use corpus_kit::encoder::{PairScorer, SpanEncoder};

use super::{RuntimeAccountedPairScorer, RuntimeAccountedSpanEncoder, RuntimeModelAllocationLease};
use crate::dead_reason_stand_in::DeadReasonStandIn;

fn lease() -> RuntimeModelAllocationLease {
    RuntimeModelAllocationLease { id: "lease".into(), release: Arc::new(|_| {}) }
}

#[test]
fn runtime_accounted_wrappers_forward_dead_reason() {
    for (name, reason, expected) in [("live", None, None), ("dead", Some("m: dead since X"), Some("m: dead since X"))] {
        let reason = reason.map(str::to_owned);
        let encoder = RuntimeAccountedSpanEncoder::new(Box::new(DeadReasonStandIn(reason.clone())), lease());
        let scorer = RuntimeAccountedPairScorer::new(Box::new(DeadReasonStandIn(reason)), lease());
        assert_eq!(SpanEncoder::dead_reason(&encoder).as_deref(), expected, "{name} encoder");
        assert_eq!(PairScorer::dead_reason(&scorer).as_deref(), expected, "{name} scorer");
    }
}
