// codechi:test rit
use super::{check_judge_vitisai, JudgeVitisai};
use fact_extraction_kit::FactExtractionError;
use std::collections::BTreeMap;

const SHAPE: &str = "judge manifest vitisai must be experiment_features and provider_options";

fn outcome(manifest: &[u8]) -> Result<Option<JudgeVitisai>, String> {
    match check_judge_vitisai(manifest) {
        Ok(vitisai) => Ok(vitisai),
        Err(FactExtractionError::InvalidRequest(reason)) => Err(reason),
        Err(other) => panic!("unexpected error for {manifest:?}: {other:?}"),
    }
}

fn settings(features: &[&str], options: &[(&str, &str)]) -> Result<Option<JudgeVitisai>, String> {
    Ok(Some(JudgeVitisai {
        experiment_features: features.iter().map(|feature| feature.to_string()).collect(),
        provider_options: options.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect::<BTreeMap<_, _>>(),
    }))
}

#[test]
fn check_judge_vitisai_reads_the_block_or_refuses_it() {
    let invalid = Err("judge manifest is invalid".to_owned());
    let refused = Err(SHAPE.to_owned());
    let cases: &[(&[u8], Result<Option<JudgeVitisai>, String>)] = &[
        (br#"{}"#, Ok(None)),
        (br#"{"start_chip":"gpu"}"#, Ok(None)),
        (br#"{"vitisai":{"experiment_features":["PartitionBarrier"],"provider_options":{"graph_split_export_tensor_names":"/LayerNormalization_24_output_0"}}}"#,
         settings(&["PartitionBarrier"], &[("graph_split_export_tensor_names", "/LayerNormalization_24_output_0")])),
        (br#"{"vitisai":{"experiment_features":[],"provider_options":{}}}"#, settings(&[], &[])),
        (br#"{"vitisai":{"provider_options":{"b":"2","a":"1"},"experiment_features":["B","A"]}}"#,
         settings(&["B", "A"], &[("a", "1"), ("b", "2")])),
        (br#"{"vitisai":null}"#, refused.clone()),
        (br#"{"vitisai":[]}"#, refused.clone()),
        (br#"{"vitisai":"PartitionBarrier"}"#, refused.clone()),
        (br#"{"vitisai":{}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[]}}"#, refused.clone()),
        (br#"{"vitisai":{"provider_options":{}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[],"provider_options":{},"extra":1}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[],"options":{}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[""],"provider_options":{}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[1],"provider_options":{}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":"PartitionBarrier","provider_options":{}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":null,"provider_options":{}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[],"provider_options":{"a":1}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[],"provider_options":{"a":null}}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[],"provider_options":[]}}"#, refused.clone()),
        (br#"{"vitisai":{"experiment_features":[],"provider_options":null}}"#, refused),
        (br#"{"vitisai":{"experiment_features":[],"provider_options":{"config_file":"vaip.json"}}}"#,
         Err("judge manifest vitisai provider_options must not carry config_file".to_owned())),
        (b"", invalid.clone()),
        (b"[]", invalid.clone()),
        (&[0xff], invalid),
    ];
    for (manifest, expected) in cases {
        assert_eq!(&outcome(manifest), expected, "{}", String::from_utf8_lossy(manifest));
    }
}
