// codechi:test rit
use super::*;
use fact_extraction_kit::FactExtractionError;
use serde_json::{json, Value};
use std::path::PathBuf;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("native-fact-package-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(root.join("onnx")).unwrap();
        for graph in ["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx", "decode_b.onnx.data"] {
            std::fs::write(root.join("onnx").join(graph), b"graph fixture").unwrap();
        }
        std::fs::write(root.join("tokenizer.json"), b"{}").unwrap();
        Self(root)
    }
    fn tiny(&self) -> Value {
        json!({"version":1,"engine":"tiny","mode":"all",
            "extractorRevision":NativeTinyFactPackage::REVISION,
            "extractorAsset":self.0.join("onnx"),
            "extractorTokenizer":self.0.join("tokenizer.json")})
    }
    fn load(&self, value: &Value) -> Result<NativeFactPackage, FactExtractionError> {
        let path = self.0.join("package.json");
        std::fs::write(&path, serde_json::to_vec(value).unwrap()).unwrap();
        NativeFactPackage::load(&path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn tiny_explicit_and_legacy_engine_use_the_same_assets() {
    let fixture = Fixture::new();
    let mut value = fixture.tiny();
    for explicit in [true, false] {
        if !explicit { value.as_object_mut().unwrap().remove("engine"); }
        let NativeFactPackage::Tiny(package) = fixture.load(&value).unwrap();
        assert_eq!(package.extractor_asset, fixture.0.join("onnx").to_str().unwrap());
        assert_eq!(package.extractor_revision, NativeTinyFactPackage::REVISION);
    }
}

#[test]
fn retired_engines_are_rejected() {
    let fixture = Fixture::new();
    for engine in ["nuextract2", "nuextract3"] {
        let mut value = fixture.tiny();
        value["engine"] = json!(engine);
        assert!(matches!(fixture.load(&value), Err(FactExtractionError::InvalidRequest(_))));
    }
}

#[test]
fn unsupported_identity_and_missing_assets_are_explicit_failures() {
    let fixture = Fixture::new();
    for (key, replacement) in [("engine", json!("unknown")), ("engine", Value::Null),
        ("engine", json!(1)), ("version", json!(2)), ("mode", json!("shadow")),
        ("extractorRevision", json!("unqualified-revision"))] {
        let mut value = fixture.tiny(); value[key] = replacement;
        assert!(matches!(fixture.load(&value), Err(FactExtractionError::InvalidRequest(_))));
    }
    std::fs::create_dir(fixture.0.join("partial")).unwrap();
    for graph in ["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx"] {
        std::fs::write(fixture.0.join("partial").join(graph), b"graph fixture").unwrap();
    }
    std::fs::create_dir_all(fixture.0.join("dir-graph").join("decode_b.onnx.data")).unwrap();
    for graph in ["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx"] {
        std::fs::write(fixture.0.join("dir-graph").join(graph), b"graph fixture").unwrap();
    }
    for replacement in [json!("onnx"), json!(fixture.0.join("absent")), json!(fixture.0.join("tokenizer.json")),
        json!(fixture.0.join("partial")), json!(fixture.0.join("dir-graph"))] {
        let mut value = fixture.tiny(); value["extractorAsset"] = replacement.clone();
        assert!(matches!(fixture.load(&value), Err(FactExtractionError::Unavailable(_))), "{replacement}");
    }
    let mut value = fixture.tiny();
    let asset = value["extractorAsset"].take();
    value["extractorGGUF"] = asset;
    value.as_object_mut().unwrap().remove("extractorAsset");
    assert!(matches!(fixture.load(&value), Err(FactExtractionError::InvalidRequest(_))), "the retired GGUF key");
    let mut value = fixture.tiny();
    value.as_object_mut().unwrap().remove("extractorTokenizer");
    assert!(matches!(fixture.load(&value), Err(FactExtractionError::InvalidRequest(_))));
}
