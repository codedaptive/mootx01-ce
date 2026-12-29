use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::cross_encoder_judge::CrossEncoderTokenizer;
use fact_extraction_kit_providers::FactJudgePackage;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub(super) const DIGEST: &str = "c4236ef2b29fcc514254f2f9c27210b20ab6f59720475dd5e1b7cc84f5d9c4bf";
#[derive(Deserialize)]
pub(super) struct Chunk { pub(super) text: String, pub(super) input_ids: Vec<u32> }
#[derive(Deserialize)]
pub(super) struct Row { pub(super) row_id: String, pub(super) text: String, pub(super) claim: String, #[serde(default)] pub(super) over_limit: bool, pub(super) chunks: Vec<Chunk> }
#[derive(Deserialize)]
pub(super) struct Vectors { pub(super) cases: Vec<Row>, pub(super) extra_cases: Vec<Row> }
#[derive(Deserialize)]
pub(super) struct Encoding { pub(super) text: String, pub(super) ids: Vec<u32> }
#[derive(Deserialize)]
pub(super) struct Packing { pub(super) text: String, pub(super) sentences: Vec<String>, pub(super) chunks: Vec<String> }
#[derive(Deserialize)]
pub(super) struct Pair { pub(super) chunk: String, pub(super) claim: String, pub(super) ids: Vec<u32> }
#[derive(Deserialize)]
pub(super) struct Edges { pub(super) encodings: Vec<Encoding>, pub(super) packing: Vec<Packing>, pub(super) pairs: Vec<Pair> }

fn conformance() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance") }
pub(super) fn fixture(name: &str) -> Vec<u8> { std::fs::read(conformance().join(name)).unwrap() }
pub(super) fn vectors() -> Vectors { serde_json::from_slice(&fixture("cross_encoder_judge_v1.json")).unwrap() }
pub(super) fn edges() -> Edges { serde_json::from_slice(&fixture("cross_encoder_tokenizer_edges_v1.json")).unwrap() }
pub(super) fn manifest() -> Value {
    json!({"schema_version":2, "architecture":"cross-encoder-judge-v1", "runtime":"onnx",
        "prompt_format":"cross-encoder-nli-chunkmax-v2", "template_sha256":DIGEST,
        "files":{"model":"model.onnx", "tokenizer":"tokenizer.json"}, "max_tokens":512})
}
pub(super) fn package(tokenizer: &[u8], manifest: Value) -> tempfile::TempDir {
    fact_judge_package_rules::package(&[("model.onnx", b"dummy"), ("tokenizer.json", tokenizer)], manifest)
}
pub(super) fn refusal(tokenizer: &[u8], manifest: Value) -> FactExtractionError {
    let dir = package(tokenizer, manifest);
    match FactJudgePackage::load(dir.path(), DIGEST) { Ok(_) => panic!("package loaded"), Err(e) => e }
}
pub(super) fn tokenizer() -> CrossEncoderTokenizer {
    CrossEncoderTokenizer::load(&conformance().join("cross_encoder_tokenizer_v1.json")).unwrap()
}

mod fact_judge_package_rules {
    use serde_json::{json, Value};
    use sha2::{Digest, Sha256};

    /// A package directory with `files` (relative path → bytes) and a manifest
    /// built from `manifest` over them, `files_sha256` covering every file.
    pub(super) fn package(files: &[(&str, &[u8])], manifest: Value) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let mut pins = serde_json::Map::new();
        for (path, bytes) in files {
            let full = dir.path().join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(&full, bytes).unwrap();
            pins.insert(path.to_string(), json!(format!("{:x}", Sha256::digest(bytes))));
        }
        let mut manifest = manifest;
        manifest["files_sha256"] = Value::Object(pins);
        std::fs::write(dir.path().join("judge_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        dir
    }
}
