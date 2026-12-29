// codechi:test rit
use fact_extraction_kit_providers::FactJudgePackage;
use model_runtime_kit::export_receipt::MAXIMUM_BYTES;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub(super) fn package(files: &[(&str, &[u8])], unpinned: &[&str], manifest: Value) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut pins = serde_json::Map::new();
    for (path, bytes) in files {
        let full = dir.path().join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, bytes).unwrap();
        if !unpinned.contains(path) {
            pins.insert(path.to_string(), json!(format!("{:x}", Sha256::digest(bytes))));
        }
    }
    let mut manifest = manifest;
    manifest["files_sha256"] = Value::Object(pins);
    std::fs::write(dir.path().join("judge_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    dir
}

const DIGEST: &str = "c4236ef2b29fcc514254f2f9c27210b20ab6f59720475dd5e1b7cc84f5d9c4bf";
const CROSS_ENCODER_FILES: [(&str, &[u8]); 2] = [("model.onnx", b"onnx"), ("tokenizer.json", b"{}")];

fn cross_encoder_manifest() -> Value {
    json!({"schema_version": 2, "architecture": "cross-encoder-judge-v1", "runtime": "onnx",
           "prompt_format": "cross-encoder-nli-chunkmax-v2", "template_sha256": DIGEST,
           "files": {"model": "model.onnx", "tokenizer": "tokenizer.json"}, "max_tokens": 512})
}

fn refusal(files: &[(&str, &[u8])], unpinned: &[&str], manifest: Value) -> String {
    let dir = package(files, unpinned, manifest);
    match FactJudgePackage::load(dir.path(), DIGEST) {
        Ok(_) => panic!("the package loaded"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_model_package_for_another_runtime_or_with_bad_fields_is_refused_with_its_reason() {
    let with = |key: &str, value: Value| {
        let mut m = cross_encoder_manifest();
        m[key] = value;
        m
    };
    let without = |key: &str| {
        let mut m = cross_encoder_manifest();
        m.as_object_mut().unwrap().remove(key);
        m
    };
    let cases: Vec<(Value, &str)> = vec![
        (with("runtime", json!("coreai")), "judge package is for the coreai runtime; this port runs onnx"),
        (with("runtime", json!("candle")), "judge package is for the candle runtime; this port runs onnx"),
        ({
            let mut m = with("runtime", json!("coreai"));
            m["prompt_format"] = json!("wrong-format");
            m
        }, "judge package is for the coreai runtime; this port runs onnx"),
        (with("runtime", json!("mlx")), "unsupported judge runtime"),
        (without("runtime"), "judge package names no runtime"),
        (with("architecture", json!("laya-judge-v1")), "unsupported judge architecture"),
        (with("architecture", json!("bonsai-heads-v1")), "unsupported judge architecture"),
        (with("architecture", json!("bonsai-lora-v1")), "unsupported judge architecture"),
        (with("prompt_format", json!("cross-encoder-nli-chunkmax-v1")), "judge prompt_format is not the architecture's own"),
        (with("prompt_format", json!("")), "judge prompt_format is empty"),
        (without("files"), "judge package names no files"),
        (with("files", json!({"model": "model.onnx"})), "judge files name the wrong roles"),
        (with("files", json!({"model": "model.onnx", "tokenizer": "tokenizer.json", "adapter": "x"})),
         "judge files name the wrong roles"),
        (with("files", json!({"model": "../model.onnx", "tokenizer": "tokenizer.json"})),
         "judge files name an invalid path"),
        (with("files", json!({"model": "/model.onnx", "tokenizer": "tokenizer.json"})),
         "judge files name an invalid path"),
        (with("files", json!({"model": "./model.onnx", "tokenizer": "tokenizer.json"})),
         "judge files name an invalid path"),
        (with("files", json!({"model": "other.onnx", "tokenizer": "tokenizer.json"})),
         "judge files name a file files_sha256 does not pin"),
        (with("template_sha256", json!("another-library")), "judge template_sha256 differs from the selector library digest"),
        (without("max_tokens"), "judge package names no max_tokens"),
        (with("max_tokens", json!(0)), "judge max_tokens is outside 1...2047"),
        (with("max_tokens", json!(2048)), "judge max_tokens is outside 1...2047"),
        (with("max_tokens", json!(-1)), "judge max_tokens is outside 1...2047"),
        (with("max_tokens", json!(10.5)), "judge manifest is invalid"),
        (with("max_tokens", json!(1024.0)), "judge manifest is invalid"),
        (with("schema_version", json!(2.0)), "judge manifest is invalid"),
        (with("schema_version", json!(-1)), "unsupported judge manifest schema_version"),
        (with("schema_version", json!(4294967298u64)), "unsupported judge manifest schema_version"),
    ];
    for (manifest, reason) in cases {
        let error = refusal(&CROSS_ENCODER_FILES, &[], manifest.clone());
        assert!(error.ends_with(reason), "{manifest}: {error}");
    }
    let tokenizer = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../Tests/Conformance/cross_encoder_tokenizer_v1.json")).unwrap();
    let oversize = vec![b' '; usize::try_from(MAXIMUM_BYTES + 1).unwrap()];
    let receipt_cases: [(&str, &str, &str, &str, &[u8], &[&str]); 5] = [
        ("tokenizer role", "model.onnx", "export-receipt.json", "export-receipt.json", b"{}", &[]),
        ("model role", "export-receipt.json", "tokenizer.json", "export-receipt.json", b"{}", &[]),
        ("another case", "model.onnx", "Export-Receipt.json", "Export-Receipt.json", b"{}", &[]),
        ("oversize", "model.onnx", "export-receipt.json", "export-receipt.json", &oversize, &[]),
        ("unpinned", "model.onnx", "export-receipt.json", "export-receipt.json", b"{}", &["export-receipt.json"]),
    ];
    for (label, model, tokenizer_role, receipt, bytes, unpinned) in receipt_cases {
        let manifest = with("files", json!({"model": model, "tokenizer": tokenizer_role}));
        let error = refusal(&[("model.onnx", b"onnx"), ("tokenizer.json", &tokenizer), (receipt, bytes)], unpinned, manifest);
        assert!(error.ends_with("judge package role names the export receipt"), "{label}: {error}");
    }
    let table: &[u8] = br#"{"default_confidence": 0.5, "entries": []}"#;
    for (key, value) in [("runtime", json!("onnx")), ("max_tokens", json!(512))] {
        let mut stub = json!({"schema_version": 2, "architecture": "stub-judge-v1",
            "prompt_format": "judge-prompt-v1", "template_sha256": DIGEST});
        stub[key] = value;
        assert!(refusal(&[("stub_judge_table.json", table)], &[], stub).ends_with("the stub judge takes no runtime, files or max_tokens"));
    }
}

const V2_MODEL: &[u8] = b"onnx graph";

fn v2_files() -> Vec<(&'static str, Vec<u8>)> {
    let tokenizer = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../Tests/Conformance/cross_encoder_tokenizer_v1.json")).unwrap();
    vec![("model.onnx", V2_MODEL.to_vec()), ("model.weights", b"weights".to_vec()), ("tokenizer.json", tokenizer)]
}

fn v2_manifest() -> Value {
    json!({"schema_version": 2, "architecture": "cross-encoder-judge-v2", "runtime": "onnx",
           "prompt_format": "cross-encoder-nli-chunkmax-v2", "template_sha256": DIGEST,
           "files": {"model": "model.onnx", "tokenizer": "tokenizer.json"}, "max_tokens": 512,
           "scores_columns": 4, "labels": 3, "support_index": 0, "rungs": [512],
           "asset_sha256": format!("{:x}", Sha256::digest(V2_MODEL))})
}

fn v2_load(manifest: Value, raw: &[(&str, &str)]) -> Result<FactJudgePackage, String> {
    let files = v2_files();
    let borrowed: Vec<(&str, &[u8])> = files.iter().map(|(path, bytes)| (*path, bytes.as_slice())).collect();
    let dir = package(&borrowed, &[], manifest);
    let path = dir.path().join("judge_manifest.json");
    let mut text = std::fs::read_to_string(&path).unwrap();
    for (placeholder, token) in raw {
        text = text.replace(&format!("\"{placeholder}\""), token);
    }
    std::fs::write(&path, text).unwrap();
    FactJudgePackage::load(dir.path(), DIGEST).map_err(|error| error.to_string())
}

#[test]
fn a_cross_encoder_v2_package_is_refused_with_its_first_broken_rule() {
    const SCORES: &str = "judge manifest scores_columns must be a positive integer";
    const LABELS: &str = "judge manifest labels must be an integer from 1 to scores_columns";
    const SUPPORT: &str = "judge manifest support_index must be an integer below labels";
    const RUNGS: &str = "judge manifest rungs must be ascending positive integers ending at max_tokens";
    const ONNX_RUNGS: &str = "judge manifest rungs must be [max_tokens] on onnx";
    const ASSET: &str = "judge manifest asset_sha256 does not match the model asset";
    const VITISAI: &str = "judge manifest vitisai must be experiment_features and provider_options";
    let with = |changes: &[(&str, Option<Value>)]| {
        let mut m = v2_manifest();
        for (key, value) in changes {
            match value {
                Some(value) => m[*key] = value.clone(),
                None => { m.as_object_mut().unwrap().remove(*key); }
            }
        }
        m
    };
    let weights_sha = format!("{:x}", Sha256::digest(b"weights"));
    let cases: Vec<(&str, Value, &[(&str, &str)], &str)> = vec![
        ("scores_columns 4.0", with(&[("scores_columns", Some(json!(4.0)))]), &[], SCORES),
        ("scores_columns 1e1", with(&[("scores_columns", Some(json!("@1e1")))]), &[("@1e1", "1e1")], SCORES),
        ("scores_columns 0", with(&[("scores_columns", Some(json!(0)))]), &[], SCORES),
        ("scores_columns -1", with(&[("scores_columns", Some(json!(-1)))]), &[], SCORES),
        ("scores_columns a string", with(&[("scores_columns", Some(json!("4")))]), &[], SCORES),
        ("scores_columns absent", with(&[("scores_columns", None)]), &[], SCORES),
        ("labels 0", with(&[("labels", Some(json!(0)))]), &[], LABELS),
        ("labels past scores_columns", with(&[("labels", Some(json!(5)))]), &[], LABELS),
        ("labels 3.0", with(&[("labels", Some(json!(3.0)))]), &[], LABELS),
        ("labels absent", with(&[("labels", None)]), &[], LABELS),
        ("support_index == labels", with(&[("support_index", Some(json!(3)))]), &[], SUPPORT),
        ("support_index -1", with(&[("support_index", Some(json!(-1)))]), &[], SUPPORT),
        ("support_index 0.0", with(&[("support_index", Some(json!(0.0)))]), &[], SUPPORT),
        ("support_index absent", with(&[("support_index", None)]), &[], SUPPORT),
        ("rungs []", with(&[("rungs", Some(json!([])))]), &[], RUNGS),
        ("rungs descending", with(&[("rungs", Some(json!([256, 128])))]), &[], RUNGS),
        ("rungs ending short of max_tokens", with(&[("rungs", Some(json!([256])))]), &[], RUNGS),
        ("rungs from 0", with(&[("rungs", Some(json!([0, 512])))]), &[], RUNGS),
        ("rungs repeated", with(&[("rungs", Some(json!([512, 512])))]), &[], RUNGS),
        ("rungs [512.0]", with(&[("rungs", Some(json!([512.0])))]), &[], RUNGS),
        ("rungs [5.12e2]", with(&[("rungs", Some(json!(["@rung"])))]), &[("@rung", "5.12e2")], RUNGS),
        ("rungs not an array", with(&[("rungs", Some(json!(512)))]), &[], RUNGS),
        ("rungs absent", with(&[("rungs", None)]), &[], RUNGS),
        ("rungs [256, 512] on onnx", with(&[("rungs", Some(json!([256, 512])))]), &[], ONNX_RUNGS),
        ("asset_sha256 wrong", with(&[("asset_sha256", Some(json!("0".repeat(64))))]), &[], ASSET),
        ("asset_sha256 of the weights", with(&[("asset_sha256", Some(json!(weights_sha)))]), &[], ASSET),
        ("asset_sha256 absent", with(&[("asset_sha256", None)]), &[], ASSET),
        ("scores_columns and labels", with(&[("scores_columns", Some(json!(0))), ("labels", Some(json!(0)))]), &[], SCORES),
        ("labels and support_index", with(&[("labels", Some(json!(9))), ("support_index", Some(json!(9)))]), &[], LABELS),
        ("support_index and rungs", with(&[("support_index", Some(json!(5))), ("rungs", Some(json!([])))]), &[], SUPPORT),
        ("rungs and asset_sha256", with(&[("rungs", Some(json!([256]))), ("asset_sha256", None)]), &[], RUNGS),
        ("onnx rungs and asset_sha256", with(&[("rungs", Some(json!([256, 512]))), ("asset_sha256", None)]), &[], ONNX_RUNGS),
        ("start_chip before the v2 fields", with(&[("start_chip", Some(json!("tpu"))), ("scores_columns", None)]), &[],
         "judge manifest start_chip must be gpu, neural_engine or cpu"),
        ("vitisai provider_options config_file",
         with(&[("vitisai", Some(json!({"experiment_features": [], "provider_options": {"config_file": "vaip.json"}})))]), &[],
         "judge manifest vitisai provider_options must not carry config_file"),
        ("start_chip before vitisai", with(&[("start_chip", Some(json!("tpu"))), ("vitisai", Some(json!(null)))]), &[],
         "judge manifest start_chip must be gpu, neural_engine or cpu"),
        ("vitisai before the v2 fields", with(&[("vitisai", Some(json!(null))), ("scores_columns", None)]), &[], VITISAI),
        ("roles before the v2 fields", with(&[("files", Some(json!({"model": "model.onnx"}))), ("scores_columns", None)]), &[],
         "judge files name the wrong roles"),
        ("v2 on coreai", with(&[("runtime", Some(json!("coreai"))), ("scores_columns", None)]), &[],
         "judge package is for the coreai runtime; this port runs onnx"),
        ("v2 on candle", with(&[("runtime", Some(json!("candle"))), ("scores_columns", None)]), &[],
         "judge package is for the candle runtime; this port runs onnx"),
        ("v2 with v1's coreai format", with(&[("prompt_format", Some(json!("cross-encoder-nli-chunkmax-v1")))]), &[],
         "judge prompt_format is not the architecture's own"),
    ];
    for (label, manifest, raw, reason) in cases {
        match v2_load(manifest, raw) {
            Ok(_) => panic!("{label}: the package loaded"),
            Err(error) => assert!(error.ends_with(reason), "{label}: {error}"),
        }
    }
}

#[test]
fn a_cross_encoder_v2_field_is_refused_before_the_files_are_hashed() {
    let files = v2_files();
    let borrowed: Vec<(&str, &[u8])> = files.iter().map(|(path, bytes)| (*path, bytes.as_slice())).collect();
    let mut manifest = v2_manifest();
    manifest["labels"] = json!(0);
    let dir = package(&borrowed, &[], manifest);
    std::fs::write(dir.path().join("model.weights"), b"changed").unwrap();
    let error = FactJudgePackage::load(dir.path(), DIGEST).err().expect("refused").to_string();
    assert!(error.ends_with("judge manifest labels must be an integer from 1 to scores_columns"), "{error}");
}

#[test]
fn a_valid_cross_encoder_v2_package_on_onnx_loads() {
    let mut with_vitisai = v2_manifest();
    with_vitisai["vitisai"] = json!({"experiment_features": ["PartitionBarrier"],
        "provider_options": {"graph_split_export_tensor_names": "/LayerNormalization_24_output_0"}});
    for (label, manifest) in [("plain", v2_manifest()), ("J-v23 vitisai", with_vitisai)] {
        let loaded = v2_load(manifest, &[]).unwrap_or_else(|error| panic!("{label}: refused: {error}"));
        assert_eq!(loaded.architecture, "cross-encoder-judge-v2", "{label}");
        assert_eq!(loaded.prompt_format, "cross-encoder-nli-chunkmax-v2", "{label}");
        assert_eq!(loaded.runtime.as_deref(), Some("onnx"), "{label}");
    }
}

#[test]
fn a_judge_manifest_not_well_formed_is_refused_first() {
    let mut schema3 = cross_encoder_manifest();
    schema3["schema_version"] = json!(3);
    assert!(refusal(&CROSS_ENCODER_FILES, &[], schema3.clone()).contains("unsupported judge manifest schema_version"));
    let dir = package(&CROSS_ENCODER_FILES, &[], schema3);
    let path = dir.path().join("judge_manifest.json");
    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, [&[0xEF, 0xBB, 0xBF][..], &bytes].concat()).unwrap();
    let error = FactJudgePackage::load(dir.path(), DIGEST).err().expect("refused").to_string();
    assert!(error.contains("judge manifest is invalid"), "{error}");
}
