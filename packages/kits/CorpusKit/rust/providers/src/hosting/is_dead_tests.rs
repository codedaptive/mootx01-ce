// codechi:test zut
use model_runtime_kit::{HostedPairScorer, HostedSpanEncoder};

use super::{HostedEncoder, HostedScorer};
use crate::dead_reason_stand_in::DeadReasonStandIn as StandIn;

#[test]
fn is_dead_follows_the_wrapped_dead_reason() {
    for (name, reason, expected) in [("live", None, false), ("dead", Some("m: dead since a run threw"), true)] {
        let reason = reason.map(str::to_owned);
        let encoder = HostedEncoder { model: "m".into(), encoder: Box::new(StandIn(reason.clone())) };
        let scorer = HostedScorer { model: "m".into(), scorer: Box::new(StandIn(reason)) };
        assert_eq!(encoder.is_dead(), expected, "{name} encoder");
        assert_eq!(scorer.is_dead(), expected, "{name} scorer");
    }
}
