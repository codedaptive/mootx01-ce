// codechi:test zit
use super::*;
use ModelComputeUnit::*;

#[test]
fn the_ladder_order_and_spelling() {
    assert_eq!(NeuralEngine.fallback_order(), [NeuralEngine, Gpu, Cpu]);
    assert_eq!(Gpu.fallback_order(), [Gpu, Cpu]);
    assert_eq!(Cpu.fallback_order(), [Cpu]);
    for unit in ModelComputeUnit::ALL { assert_eq!(ModelComputeUnit::named(unit.as_str()), Some(unit)); }
    assert_eq!(ModelComputeUnit::named("neural_engine"), None);
}

#[test]
fn a_placement_crosses_the_wire_with_the_swift_keys() {
    let placement = ModelPlacement { model: "llmlingua".into(), requested_unit: NeuralEngine, unit: Gpu,
        fallback_reason: Some("neural-engine: busy".into()) };
    let json = serde_json::to_value(&placement).unwrap();
    assert_eq!(json, serde_json::json!({"model": "llmlingua", "requestedUnit": "neural-engine", "unit": "gpu",
        "fallbackReason": "neural-engine: busy"}));
    assert_eq!(serde_json::from_value::<ModelPlacement>(json).unwrap(), placement);
    let on = ModelPlacement { fallback_reason: None, unit: NeuralEngine, ..placement };
    assert_eq!(serde_json::to_value(&on).unwrap().get("fallbackReason"), None);
    assert_eq!(on.to_string(), "llmlingua: requested neural-engine, loaded on neural-engine");
}

#[test]
fn record_for_keeps_the_latest_placement_per_model_and_start_unit() {
    let record = ModelPlacements::default();
    let placement = |model: &str, unit| ModelPlacement {
        model: model.into(), requested_unit: NeuralEngine, unit, fallback_reason: None,
    };
    for (model, start, unit) in [
        ("z", None, Cpu), ("a", Some(Cpu), Cpu), ("a", Some(Gpu), Gpu),
        ("a", None, NeuralEngine), ("a", Some(Gpu), Cpu), ("a", Some(NeuralEngine), Gpu),
    ] {
        record.record_for(placement(model, unit), start);
    }
    assert_eq!(record.all(), [placement("a", Gpu), placement("a", Cpu),
        placement("a", Cpu), placement("z", Cpu)]);
}

#[test]
fn unsent_placements_are_taken_once_and_the_latest_is_kept() {
    let record = ModelPlacements::default();
    let first = ModelPlacement { model: "tiny".into(), requested_unit: Gpu, unit: Gpu, fallback_reason: None };
    let second = ModelPlacement { unit: Cpu, fallback_reason: Some("gpu: no device".into()), ..first.clone() };
    record.record(first.clone());
    record.record(second.clone());
    assert_eq!(record.take_unsent(), [first, second.clone()]);
    assert!(record.take_unsent().is_empty());
    assert_eq!(record.all(), [second]);
}
