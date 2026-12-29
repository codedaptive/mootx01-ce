use serde_json::Value;
use super::LoraRefusal;

pub(super) fn lora_refusal_table() -> Vec<(String, LoraRefusal, String)> {
    let vectors: Value = serde_json::from_slice(include_bytes!(
        "../../../Tests/Conformance/lora_refusal_text_v1.json"
    )).unwrap();
    assert_eq!(vectors["schema"], "lora-refusal-text-v1");
    vectors["rows"].as_array().unwrap().iter().map(|row| {
        let case = row["case"].as_str().unwrap();
        (case.to_owned(), refusal(case, &row["fields"]), row["text"].as_str().unwrap().to_owned())
    }).collect()
}

fn refusal(case: &str, fields: &Value) -> LoraRefusal {
    use LoraRefusal::*;
    let text = |key: &str| fields[key].as_str().unwrap().to_owned();
    let strings = |key: &str| serde_json::from_value::<Vec<String>>(fields[key].clone()).unwrap();
    let adapter = || text("adapter");
    let tensor = || text("tensor");
    match case {
        "malformedBaseManifest" => MalformedBaseManifest { reason: text("reason") },
        "missingAdapterID" => MissingAdapterId { package: text("package") },
        "malformedManifest" => MalformedManifest { adapter: adapter(), reason: text("reason") },
        "baseChecksumMismatch" => BaseChecksumMismatch {
            adapter: adapter(), expected: text("expected"), found: text("found"),
        },
        "projectionListMismatch" => ProjectionListMismatch {
            adapter: adapter(), expected: strings("expected"), found: strings("found"),
        },
        "tensorNamesMismatch" => TensorNamesMismatch {
            adapter: adapter(), missing: strings("missing"), unexpected: strings("unexpected"),
        },
        "shapeMismatch" => ShapeMismatch {
            adapter: adapter(), tensor: tensor(), expected: serde_json::from_value(fields["expected"].clone()).unwrap(),
            found: serde_json::from_value(fields["found"].clone()).unwrap(),
        },
        "unsupportedDType" => UnsupportedDType { adapter: adapter(), tensor: tensor(), dtype: text("dtype") },
        "rankMismatch" => RankMismatch {
            adapter: adapter(), tensor: tensor(), rank: serde_json::from_value(fields["rank"].clone()).unwrap(),
        },
        "tensorSizeMismatch" => TensorSizeMismatch { adapter: adapter(), tensor: tensor() },
        "malformedTensorFile" => MalformedTensorFile { adapter: adapter(), reason: text("reason") },
        "adapterNotInstalled" => AdapterNotInstalled { adapter: adapter() },
        "noAdapter" => NoAdapter { request_id: text("requestID").parse().unwrap() },
        "resourceDenied" => ResourceDenied { adapter: adapter() },
        "adapterInputInStep" => AdapterInputInStep { input: text("input") },
        _ => panic!("unknown refusal {case}"),
    }
}
