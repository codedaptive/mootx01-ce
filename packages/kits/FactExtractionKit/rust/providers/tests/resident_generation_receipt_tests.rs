use crate::resident_generation_receipt::{resident_generation_merged as merge, resident_generation_run as run_receipt};
use crate::resident_generation_record::record;
use model_runtime_kit::RuntimeFailure;
use serde_json::{json, Value};

#[test]
fn resident_generation_run() {
    assert_eq!(run_receipt(&record(), "contact-v1", "rust", 1234, "rss").unwrap(), json!({
        "schema": "resident-generation-v2", "port": "rust", "run_id": "aabbccdd-0000-4000-8000-000000000001",
        "assets": [{"step": "prefill", "path": "prefill.onnx", "files": [{"path": "prefill.onnx", "sha256": "aaa"}]},
                   {"step": "decode", "path": "decode.aimodel", "files": [
                       {"path": "decode.aimodel/model.mil", "sha256": "bbb"},
                       {"path": "decode.aimodel/weights/weight.bin", "sha256": "ccc"}]}],
        "adapter_id": "contact-v1", "peak_bytes": 1234, "peak_method": "rss"
    }));
    for index in [0, 1] {
        let mut missing = record();
        missing.assets[index].files.clear();
        assert_eq!(run_receipt(&missing, "contact-v1", "rust", 1234, "rss"),
            Err(RuntimeFailure::AssetMismatch.to_string()), "asset {index}");
    }
}

#[test]
fn resident_generation_merged() {
    let run = |id: &str, peak: i64, port: &str| json!({"schema":"resident-generation-v2", "port":port,
        "run_id":id, "assets":[], "adapter_id":"contact-v1", "peak_bytes":peak, "peak_method":"rss"});
    let current = run("d", 4, "rust");
    let cases: Vec<(Option<Value>, Value, Value)> = vec![
        (None, json!(["d"]), json!({"runs":1,"peak_bytes_max":4,"peak_method":"rss","run_ids":["d"],"complete":false})),
        (Some(json!({"schema":"resident-generation-v2","port":"rust","runs":[run("a", 50, "rust"),run("b", 8, "rust"),run("c", 12, "rust")]})),
            json!(["b","c","d"]), json!({"runs":3,"peak_bytes_max":12,"peak_method":"rss","run_ids":["b","c","d"],"complete":true})),
        (Some(json!({"schema":"resident-generation-v2","port":"rust","runs":[run("d", 99, "rust"),run("b", 8, "rust")]})),
            json!(["b","d"]), json!({"runs":2,"peak_bytes_max":8,"peak_method":"rss","run_ids":["b","d"],"complete":false})),
        (Some(json!({"schema":"resident-generation-v2","port":"swift","runs":[run("a", 50, "swift")]})),
            json!(["d"]), json!({"runs":1,"peak_bytes_max":4,"peak_method":"rss","run_ids":["d"],"complete":false})),
        (Some(json!({"schema":"other","port":"rust","runs":[run("a", 50, "rust")]})),
            json!(["d"]), json!({"runs":1,"peak_bytes_max":4,"peak_method":"rss","run_ids":["d"],"complete":false})),
        (Some(json!({"schema":"resident-generation-v1","port":"rust","runs":[
            {"schema":"resident-generation-v1","port":"rust","run_id":"a","peak_bytes":50},
            {"schema":"resident-generation-v1","port":"rust","run_id":"b","peak_bytes":8},
            {"schema":"resident-generation-v1","port":"rust","run_id":"c","peak_bytes":12}
        ]})), json!(["d"]),
            json!({"runs":1,"peak_bytes_max":4,"peak_method":"rss","run_ids":["d"],"complete":false})),
        (Some(json!({"schema":"resident-generation-v2","port":"rust","runs":[
            run("a", 8, "rust"), run("foreign", 99, "swift"),
            {"port":"rust", "run_id":"no-schema", "peak_bytes":100}
        ]})), json!(["a","d"]),
            json!({"runs":2,"peak_bytes_max":8,"peak_method":"rss","run_ids":["a","d"],"complete":false})),
    ];
    for (previous, ids, summary) in cases {
        let merged = merge(previous.as_ref(), &current);
        assert_eq!(merged["summary"], summary);
        assert_eq!(Value::Array(merged["runs"].as_array().unwrap().iter().map(|r| r["run_id"].clone()).collect()), ids);
        for (key, value) in current.as_object().unwrap() { assert_eq!(&merged[key], value); }
    }
}
