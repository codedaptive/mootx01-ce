// codechi:test rit
use cognition_kit::composed_recall::{
    ComposedRecallConfig, ComposedSelect, ComposedSequence, GatherCombine, GatherSource,
};
use genius_locus_kit::composed_recall_operators::{
    PickMode, ScoreAggregate, ScoreSignal, SequenceKey, SplitRule, UnitOrder, UnitThreshold,
};
use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use super::support::cases;

// MARK: - Tests

#[test]
fn the_wire_configuration_decodes_to_the_same_value_in_both_ports_and_round_trips() {
    let wire = cases().wire;
    let anchor = "0c000000-0000-4000-8000-000000000001".to_string();
    let expected = ComposedRecallConfig {
        query: "trail running".to_string(),
        gather: vec![
            GatherSource::Chain {
                anchor_ids: vec![anchor],
                kinds: vec![TunnelKind::Parent],
                direction: TunnelReadDirection::Incoming,
                depth: 1,
            },
            GatherSource::Search { door: "recall_shaped".to_string(), query: Some("running".to_string()), limit: 7 },
            GatherSource::Search { door: "memory_search".to_string(), query: None, limit: 5 },
        ],
        combine: GatherCombine::Feed,
        sequence: ComposedSequence {
            key: SequenceKey::ChainPosition { kind: TunnelKind::RespondsTo },
            split: SplitRule::ChainBreak { kind: TunnelKind::RespondsTo },
            unit_order: UnitOrder::FirstTime,
            newest_first: false,
        },
        select: ComposedSelect {
            score: vec![ScoreSignal::Bm25, ScoreSignal::Span, ScoreSignal::Fact],
            aggregate: ScoreAggregate::Mean,
            thresholds: vec![
                UnitThreshold::Floor { signal: ScoreSignal::Bm25, value: 1.5 },
                UnitThreshold::TopN { signal: ScoreSignal::Span, n: 3 },
                UnitThreshold::TopBand { signal: ScoreSignal::Fact, fraction: 0.5 },
                UnitThreshold::TimeWindow { seconds: 86_400 },
                UnitThreshold::LastUnits { k: 2 },
            ],
            revisions: false,
            pick: PickMode::Change,
        },
        limit: 2,
        unit_budget_chars: 4_000,
    };
    assert_eq!(wire, expected);
    let again: ComposedRecallConfig = serde_json::from_str(&serde_json::to_string(&wire).unwrap()).unwrap();
    assert_eq!(again, wire);
}

#[test]
fn an_unknown_operator_a_missing_slot_or_an_unknown_direction_does_not_decode() {
    let undecodable = cases().undecodable;
    assert_eq!(undecodable.len(), 4);
    for value in undecodable {
        assert!(serde_json::from_value::<ComposedRecallConfig>(value.clone()).is_err(), "{value}");
    }
}
