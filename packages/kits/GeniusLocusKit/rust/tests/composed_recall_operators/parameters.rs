// codechi:test zit
// The operator parameters: the enums round-trip in the cross-port Codable
// shape, and the walk and seed constants.

use genius_locus_kit::composed_recall_operators::{
    PickMode, ScoreAggregate, ScoreSignal, SequenceKey, SplitRule, UnitOrder, UnitThreshold, CHAIN_WALK_CEILING,
    FACT_MATCHES_PER_FACT, FACT_SEED_DEPTH,
};
use genius_locus_kit::recall_plan::RECALL_POOL_CEILING;

use super::support::load;

fn round_trip<T: serde::de::DeserializeOwned + serde::Serialize>(value: &serde_json::Value) -> serde_json::Value {
    let decoded: T = serde_json::from_value(value.clone()).unwrap_or_else(|e| panic!("decode {value}: {e}"));
    serde_json::to_value(&decoded).expect("encode")
}

#[test]
fn parameter_enums_round_trip_in_the_cross_port_codable_shape() {
    let f = load();
    assert_eq!(f.operators.codec.len(), 22);
    for sample in &f.operators.codec {
        let (kind, value) = sample.iter().next().expect("one entry");
        let back = match kind.as_str() {
            "sequenceKey" => round_trip::<SequenceKey>(value),
            "splitRule" => round_trip::<SplitRule>(value),
            "unitOrder" => round_trip::<UnitOrder>(value),
            "scoreSignal" => round_trip::<ScoreSignal>(value),
            "scoreAggregate" => round_trip::<ScoreAggregate>(value),
            "unitThreshold" => round_trip::<UnitThreshold>(value),
            "pickMode" => round_trip::<PickMode>(value),
            other => panic!("unknown codec type {other}"),
        };
        assert_eq!(&back, value, "{kind}");
    }
    // An unknown tunnel kind is refused, never defaulted.
    assert!(serde_json::from_str::<SplitRule>(r#"{"chainBreak":{"kind":42}}"#).is_err());
}

#[test]
fn the_chain_walk_ceiling_is_the_recall_pool_ceiling() {
    assert_eq!(CHAIN_WALK_CEILING, RECALL_POOL_CEILING);
    assert_eq!((FACT_SEED_DEPTH, FACT_MATCHES_PER_FACT), (10, 10));
}
