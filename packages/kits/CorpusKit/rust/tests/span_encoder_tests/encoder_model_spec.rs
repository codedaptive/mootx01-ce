// codechi:test zit
// EncoderModelSpec::floor: the floor spec round-trips as a registry row.
use corpus_kit::encoder::EncoderModelSpec;

#[test]
fn floor_spec_round_trips_as_a_registry_row() {
    let json = serde_json::to_value(EncoderModelSpec::floor()).unwrap();
    assert_eq!(json["model_id"], "minilm-l6-v2-w60");
    assert_eq!(json["window_words"], 60);
    assert_eq!(json["pooling"], "mean");
    let back: EncoderModelSpec = serde_json::from_value(json).unwrap();
    assert_eq!(back, EncoderModelSpec::floor());
}
