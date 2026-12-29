use std::fs;
use std::path::Path;
use std::process::Command;

use model_runtime_kit::{InstalledModelPackage, PinnedFile, INSTALLED_PACKAGE_FILE};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn finder_package(directory: &Path) {
    fs::create_dir_all(directory.join("templates")).unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packages/kits/FactExtractionKit/Tests/Conformance");
    let mut hashes = serde_json::Map::new();
    let mut identity = String::new();
    for name in ["age.json", "event.json"] {
        let bytes = fs::read(fixtures.join("template_projection_v2_templates").join(name)).unwrap();
        fs::write(directory.join("templates").join(name), &bytes).unwrap();
        identity += &format!("{name}\t{}\n", sha(&bytes));
        hashes.insert(name.into(), sha(&bytes).into());
    }
    let group = |variant: &str, model: &str, template: &str| json!({
        "variants": [{"id": variant, "model": model}], "templates": [template], "trusted": {template: variant},
        "cut": {variant: {template: {"byte": 128}}},
        "curves": {"K": 330, "KF": 330, "L_table": {variant: {template: (0..256).collect::<Vec<u16>>()}}}
    });
    let router = serde_json::to_vec(&json!({"schema_version": 1, "threshold_mode": "bins", "ceiling": 10,
        "groups": {"factoid": group("factoid_gliclass_plain", "gliclass", "age"),
                   "fact": group("fact_arctic_plain", "arctic", "event")}})).unwrap();
    fs::write(directory.join("router_config.json"), &router).unwrap();
    fs::write(directory.join("selector_manifest.json"), serde_json::to_vec(&json!({
        "schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": sha(identity.as_bytes()),
        "template_files_sha256": hashes, "template_identity_format": "filename-tab-sha256-newline-v1",
        "router_config_sha256": sha(&router),
        "finders": {
            "factoid": {"labels": ["age"], "label_texts": {"age": "age: the stated age of a person in years"},
                        "variants": {"factoid_gliclass_plain": ["factoid_gliclass"]}},
            "fact": {"labels": ["event"], "label_texts": {"event": "event: a completed personal event or experience"},
                     "variants": {"fact_arctic_plain": ["fact_arctic"]}}}
    })).unwrap()).unwrap();
    fs::write(directory.join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n").unwrap();
    let inputs = |names: &[&str]| -> Vec<Value> {
        names.iter().map(|name| json!({"name": name, "dtype": "Float16"})).collect()
    };
    let gliclass = json!({"schema_version": 2, "architecture": "gliclass-finder-member-v1",
        "runtime": "gliclass-onnx", "labels": ["age"], "max_labels": 1, "sequence_length": 1088,
        "temperature": 1.44, "class_token_pooling": "first",
        "inputs": inputs(&["input_high", "input_mid", "input_low", "attention_mask", "label_pool"]),
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}});
    let arctic = json!({"schema_version": 1, "architecture": "arctic-finder-member-v1",
        "heads": {"categories": {"kind": "multilabel", "labels": ["event"]}}, "head_hidden_size": 8, "temperature": 0.75,
        "output": {"name": "logits", "width": 1, "heads": [{"name": "categories", "width": 1, "columns": [0, 1]}]},
        "inputs": inputs(&["input_high", "input_mid", "input_low", "attention_mask"]),
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}});
    for (name, manifest, tokenizer, contents) in [
        ("factoid_gliclass", gliclass, "tokenizer.json", fs::read(fixtures.join("gliclass_tokenizer_v1.json")).unwrap()),
        ("fact_arctic", arctic, "vocab.txt", b"[PAD]\n[UNK]\n[CLS]\n[SEP]\nevent\n".to_vec()),
    ] {
        let member = directory.join(name);
        fs::create_dir_all(&member).unwrap();
        fs::write(member.join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        fs::write(member.join("model.onnx"), b"").unwrap();
        fs::write(member.join(tokenizer), contents).unwrap();
        fs::write(member.join("export-receipt.json"), br#"{"schema_version":1,"measured_peak_bytes":300000000}"#).unwrap();
    }
    let files = model_runtime_kit::regular_files_under(directory).unwrap().into_iter().map(|path| {
        let bytes = fs::read(directory.join(&path)).unwrap();
        PinnedFile { path, sha256: sha(&bytes), bytes: i64::try_from(bytes.len()).unwrap() }
    }).collect();
    let digest = "8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac";
    let record = InstalledModelPackage::new("kgf-finders", "finder", "onnx", digest,
        &format!("tiny-entry/q4-s42/best@{digest}"), files).unwrap();
    fs::write(directory.join(INSTALLED_PACKAGE_FILE), record.to_bytes()).unwrap();
    record.verify(directory).unwrap();
}

#[test]
fn mootai_compile_finder() {
    let scratch = TempDir::new().unwrap();
    let directory = scratch.path().join("installed-finders");
    finder_package(&directory);
    let home = scratch.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mootai"))
        .arg("compile").arg(&directory).args(["--unit", "cpu"])
        .env("HOME", &home).env("XDG_DATA_HOME", home.join("data")).env_remove("ORT_DYLIB_PATH")
        .env("LOCALAPPDATA", home.join("AppData/Local")).env("USERPROFILE", &home)
        .output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{stdout}");
    let lines: Vec<_> = stdout.lines().filter(|line| line.contains(" on cpu: ")).collect();
    assert_eq!(lines.len(), 2, "{stdout}");
    for line in &lines {
        assert_eq!(line.split_once(" on cpu: ").unwrap().1, "failed, unavailableBackend", "{stdout}");
    }
    let models: std::collections::BTreeSet<_> =
        lines.iter().map(|line| line.split(" on cpu: ").next().unwrap()).collect();
    assert_eq!(models.len(), 2, "{stdout}");
    assert!(!models.contains("installed-finders"), "{stdout}");
}
