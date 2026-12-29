// codechi:test zit
// The preset roster: balanced and unknown names resolve to None, every other
// listed name resolves, and the default weights of the signal keys.

use genius_locus_kit::recall::RecallShape;

#[test]
fn balanced_resolves_to_none() {
    // The absence of steering. None ⇒ uniform fusion ⇒ today's behaviour.
    assert!(RecallShape::preset("balanced").is_none());
}

#[test]
fn unknown_resolves_to_none() {
    assert!(RecallShape::preset("no-such-preset").is_none());
    // Unknown and balanced are indistinguishable at resolution — both None.
    assert!(RecallShape::preset("").is_none());
}

#[test]
fn preset_names_are_discoverable_and_each_resolves() {
    // Every non-balanced name in the roster resolves to a Some shape; balanced
    // is the only name that intentionally resolves to None.
    for name in RecallShape::PRESET_NAMES {
        let resolved = RecallShape::preset(name);
        if name == "balanced" {
            assert!(resolved.is_none(), "balanced must resolve to None");
        } else {
            assert!(
                resolved.is_some(),
                "preset {name} must resolve to a shape (no silent no-op)"
            );
        }
    }
    // Default roster: 26 presets (base) + 7 whole-record (conceptual, associative,
    // consensus, ri_forward, anti_redundant_ri, float-l2, float-dot) + 2 LSA
    // (lsa_forward, anti_redundant_lsa) = 35. Dense-family presets are retired.
    let retired_presets = ["ppmi_forward", "nmf_forward", "anti_redundant_nmf"];
    {
        assert_eq!(RecallShape::PRESET_NAMES.len(), 35);
        for retired in retired_presets {
            assert!(!RecallShape::PRESET_NAMES.contains(&retired), "{retired} is retired (dense families removed)");
            assert!(RecallShape::preset(retired).is_none());
        }
    }
    // `cross_encoder` is reserved (sheet §8), not implemented: absent from the
    // roster and unresolvable, so the tool rejects it as unknown.
    assert!(!RecallShape::PRESET_NAMES.contains(&"cross_encoder"));
    assert!(RecallShape::preset("cross_encoder").is_none());
}

#[test]
fn signal_vector_defaults_to_zero_every_other_key_to_one() {
    assert_eq!(RecallShape::default_weight(RecallShape::SIGNAL_VECTOR), 0.0);
    assert_eq!(RecallShape::default_weight("bm25"), 1.0);
    assert_eq!(RecallShape::default_weight(RecallShape::SIGNAL_ENCODER), 1.0);
    let empty = RecallShape::new(std::collections::HashMap::new(), None);
    assert_eq!(empty.weight(RecallShape::SIGNAL_VECTOR), 0.0);
    assert_eq!(empty.weight(RecallShape::DENSE_ENCODER), 1.0);
    assert_eq!(RecallShape::weight_or_default(&None, RecallShape::SIGNAL_VECTOR), 0.0);
    assert_eq!(RecallShape::dense_key_for_model("minilm-l6-v2-w60"), RecallShape::DENSE_ENCODER);
}

#[test]
fn facts_signal_key() {
    // signal:facts is a stage switch keyed by the facts.vectors signal id:
    // default 1.0, not a budget column. Twin of Swift
    // `RecallShapePresetTests.factsSignalKey`.
    use genius_locus_kit::recall_signal_budget::SignalColumn;
    assert_eq!(RecallShape::SIGNAL_FACTS, "signal:facts");
    assert_eq!(RecallShape::default_weight(RecallShape::SIGNAL_FACTS), 1.0);
    // Not a column-budget key: neither a budgeted column nor the agreement bonus.
    assert!(!SignalColumn::BUDGETED.iter().any(|c| c.lane_key() == RecallShape::SIGNAL_FACTS));
    assert_ne!(SignalColumn::Agreement.lane_key(), RecallShape::SIGNAL_FACTS);
    assert_eq!(genius_locus_kit::DrainStatus::FACT_VECTORS_NAME, "facts.vectors");
}
