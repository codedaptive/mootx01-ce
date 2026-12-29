// codechi:test rit
//! Tests of the encoder compute-unit settings read.

use super::*;
use corpus_kit::encoder::PlacementUnit;

/// Absent file, section or key is neural-engine for both lanes; each unit
/// reads; a bad value is refused with the key named.
#[test]
fn the_settings_parse_with_defaults_and_named_refusals() {
    let missing = std::env::temp_dir().join(format!("no-settings-{}", uuid::Uuid::new_v4()));
    assert_eq!(EncoderComputeUnits::read(&missing), Ok(EncoderComputeUnits::default()));
    let parse = |text: &str| EncoderComputeUnits::parse(text.as_bytes());
    assert_eq!(parse(r#"{"fact_extraction":{}}"#), Ok(EncoderComputeUnits::default()));
    assert_eq!(parse(r#"{"encoder":{}}"#), Ok(EncoderComputeUnits::default()));
    for (name, unit) in [("neural-engine", PlacementUnit::NeuralEngine), ("gpu", PlacementUnit::Gpu), ("cpu", PlacementUnit::Cpu)] {
        assert_eq!(parse(&format!(r#"{{"encoder":{{"compute_unit":"{name}"}}}}"#)),
            Ok(EncoderComputeUnits { compute: unit, bulk: PlacementUnit::NeuralEngine }));
        assert_eq!(parse(&format!(r#"{{"encoder":{{"bulk_compute_unit":"{name}"}}}}"#)),
            Ok(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: unit }));
    }
    for (text, reason) in [
        (r#"{"encoder":{"compute_unit":"neural_engine"}}"#, "encoder.compute_unit must be neural-engine, gpu or cpu"),
        (r#"{"encoder":{"bulk_compute_unit":"metal"}}"#, "encoder.bulk_compute_unit must be neural-engine, gpu or cpu"),
        (r#"{"encoder":{"bulk_compute_unit":1}}"#, "encoder.bulk_compute_unit must be neural-engine, gpu or cpu"),
        (r#"{"encoder":"gpu"}"#, "encoder configuration must be an object"),
        (r#"[1]"#, "encoder configuration must be an object"),
        (r#"{"encoder":{"compute_unit":"gpu",}}"#, "encoder configuration must be an object"),
        (r#"{"encoder":{"compute_unit":"gpu","compute_unit":"cpu"}}"#, "encoder configuration repeats a key"),
    ] {
        assert_eq!(parse(text), Err(reason.to_string()), "{text}");
    }
}
