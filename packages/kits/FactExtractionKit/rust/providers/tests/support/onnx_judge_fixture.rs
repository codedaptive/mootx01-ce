use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::{Mutex, MutexGuard};

use fact_extraction_kit_providers::test_support::onnx_protobuf::{delimited, integer};

fn value_info(name: &str, dtype: u64, dimensions: &[Option<u64>]) -> Vec<u8> {
    let shape: Vec<u8> = dimensions.iter().flat_map(|dim| {
        let dimension = match dim { Some(n) => integer(1, *n), None => delimited(2, b"n") };
        delimited(1, &dimension)
    }).collect();
    let tensor = [integer(1, dtype), delimited(2, &shape)].concat();
    [delimited(1, name.as_bytes()), delimited(2, &delimited(1, &tensor))].concat()
}

pub fn judge_graph(case: &str) -> Vec<u8> {
    let output_name = if case == "output_name" { "scores" } else { "logits" };
    let mut graph = delimited(2, b"judge");
    if case == "dynamic_width" {
        let tensor = [integer(1, 4), integer(2, 10), delimited(8, b"c"),
            delimited(9, &[0x00, 0x3c, 0x00, 0x3c, 0x00, 0x3c, 0x00, 0x3c])].concat();
        let nonzero = [delimited(1, b"c"), delimited(2, b"idx"), delimited(4, b"NonZero")].concat();
        let to = [delimited(1, b"to"), integer(3, 10), integer(20, 2)].concat();
        let cast = [delimited(1, b"idx"), delimited(2, b"logits"), delimited(4, b"Cast"), delimited(5, &to)].concat();
        graph.extend([delimited(1, &nonzero), delimited(1, &cast), delimited(5, &tensor)].concat());
    } else {
        let entry = [delimited(1, b"location"), delimited(2, b"model.weights")].concat();
        let tensor = [integer(1, 1), integer(1, 4), integer(2, 10), delimited(8, b"w"),
            delimited(13, &entry), integer(14, 1)].concat();
        let node = [delimited(1, b"w"), delimited(2, output_name.as_bytes()), delimited(4, b"Identity")].concat();
        graph.extend([delimited(1, &node), delimited(5, &tensor)].concat());
    }
    for name in ["input_high", "input_mid", "input_low", "attention_mask"] {
        let actual = if case == "input_name" && name == "input_high" { "input_ids" } else { name };
        let dtype = if case == "input_type" && name == "attention_mask" { 7 } else { 10 };
        let width = if case == "input_shape" { 256 } else { 512 };
        graph.extend(delimited(11, &value_info(actual, dtype, &[Some(1), Some(width)])));
    }
    let width = if case == "dynamic_width" { None } else { Some(4) };
    graph.extend(delimited(12, &value_info(output_name, 10, &[Some(1), width])));
    if case == "extra_output" {
        graph.extend(delimited(12, &value_info("w", 10, &[Some(1), Some(4)])));
    }
    let opset = [delimited(1, b""), integer(2, 13)].concat();
    [integer(1, 8), delimited(8, &opset), delimited(7, &graph)].concat()
}

pub const SELECTOR: &str = "951be323c25a741a36792f487226e214dc23903cba122a5a70a3f78c5757673a";

static JUDGE_PLACEMENT_LOCK: Mutex<()> = Mutex::new(());

pub fn judge_placement_lock() -> MutexGuard<'static, ()> {
    JUDGE_PLACEMENT_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn judge_package(case: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let tokenizer = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../Tests/Conformance/cross_encoder_tokenizer_v1.json")).unwrap();
    let graph = judge_graph(case);
    let weights = [0x00, 0x40, 0x00, 0x00, 0x00, 0xbc, 0x80, 0x48];
    let mut files: Vec<(&str, &[u8])> = vec![("model.onnx", &graph), ("tokenizer.json", &tokenizer)];
    if case != "missing_weights" && case != "dynamic_width" { files.push(("model.weights", &weights)); }
    let mut pins = serde_json::Map::new();
    for (name, bytes) in files {
        std::fs::write(dir.path().join(name), bytes).unwrap();
        pins.insert(name.to_string(), json!(format!("{:x}", Sha256::digest(bytes))));
    }
    let manifest: Value = json!({"schema_version": 2, "architecture": "cross-encoder-judge-v2", "runtime": "onnx",
        "prompt_format": "cross-encoder-nli-chunkmax-v2", "template_sha256": SELECTOR,
        "files": {"model": "model.onnx", "tokenizer": "tokenizer.json"}, "max_tokens": 512,
        "scores_columns": if case == "dynamic_width" { 5 } else { 4 }, "labels": 3,
        "support_index": 0, "rungs": [512], "start_chip": "cpu", "asset_sha256": pins["model.onnx"], "files_sha256": pins});
    std::fs::write(dir.path().join("judge_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    dir
}
