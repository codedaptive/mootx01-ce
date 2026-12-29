// codechi:test rit
use super::check_judge_start_chip;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::ModelComputeUnit;

fn outcome(manifest: &[u8]) -> Result<ModelComputeUnit, String> {
    match check_judge_start_chip(manifest) {
        Ok(unit) => Ok(unit),
        Err(FactExtractionError::InvalidRequest(reason)) => Err(reason),
        Err(other) => panic!("unexpected error for {manifest:?}: {other:?}"),
    }
}

#[test]
fn absent_and_supported_chips_name_their_unit() {
    for (manifest, unit) in [
        (r#"{}"#, ModelComputeUnit::NeuralEngine),
        (r#"{"start_chip":"gpu"}"#, ModelComputeUnit::Gpu),
        (r#"{"start_chip":"neural_engine"}"#, ModelComputeUnit::NeuralEngine),
        (r#"{"start_chip":"cpu"}"#, ModelComputeUnit::Cpu),
        (r#"{"architecture":"cross-encoder-judge-v2","start_chip":"gpu","other":42}"#, ModelComputeUnit::Gpu),
    ] {
        assert_eq!(outcome(manifest.as_bytes()), Ok(unit), "{manifest}");
    }
}

#[test]
fn unsupported_or_non_string_chips_are_refused() {
    for manifest in [
        r#"{"start_chip":"tpu"}"#,
        r#"{"start_chip":"neural-engine"}"#,
        r#"{"start_chip":"GPU"}"#,
        r#"{"start_chip":""}"#,
        r#"{"start_chip":"ane"}"#,
        r#"{"start_chip":null}"#,
        r#"{"start_chip":0}"#,
        r#"{"start_chip":1.5}"#,
        r#"{"start_chip":true}"#,
        r#"{"start_chip":false}"#,
        r#"{"start_chip":[]}"#,
        r#"{"start_chip":{}}"#,
    ] {
        assert_eq!(outcome(manifest.as_bytes()),
            Err("judge manifest start_chip must be gpu, neural_engine or cpu".to_owned()), "{manifest}");
    }
}

#[test]
fn invalid_or_non_object_manifests_are_refused() {
    let cases: &[&[u8]] = &[b"", b"{", b"[]", b"null", b"true", b"42", b"\"text\"", &[0xff]];
    for manifest in cases {
        assert_eq!(outcome(manifest), Err("judge manifest is invalid".to_owned()), "{manifest:?}");
    }
}
