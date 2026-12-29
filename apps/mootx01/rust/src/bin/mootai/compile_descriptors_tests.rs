// codechi:test rit
use std::fs;
use std::path::{Path, PathBuf};

use aria_mcp::process_model_runtime::judge_route_test_seams::fact_finders_runtime::test_package;
use fact_extraction_kit_providers::fact_judge_package::{JUDGE_MANIFEST_NAME, STUB_JUDGE_ARCHITECTURE, STUB_JUDGE_TABLE_NAME};
use fact_extraction_kit_providers::JUDGE_MANIFEST_SCHEMA_VERSION;
use model_runtime_kit::{regular_files_under, InstalledModelPackage, PinnedFile, INSTALLED_PACKAGE_FILE};
use serde_json::json;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

use super::compile_descriptors;

fn extractor_package(directory: &Path, missing: Option<&str>) {
    for (name, bytes) in [("prefill_b.onnx", "prefill"), ("prefill_b.onnx.data", "pdata"), ("decode_b.onnx", "decode"),
        ("decode_b.onnx.data", "ddata"), ("tokenizer.json", "{}"),
        ("export-receipt.json", r#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":4096}"#)] {
        if missing != Some(name) {
            std::fs::write(directory.join(name), bytes).unwrap();
        }
    }
    write_record(directory, "extractor");
}

#[test]
fn an_extractor_package_compiles_as_one_tiny_descriptor_or_is_refused() {
    let rows: [(&str, Option<&str>, Result<(usize, &str, Option<&str>), &str>); 2] = [
        ("complete", None, Ok((1, "nuextract-onnx-tiny", None))),
        ("missing decode graph", Some("decode_b.onnx"), Err("the extractor package is refused (assetMismatch)")),
    ];
    for (case, missing, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        extractor_package(dir.path(), missing);
        let compiled = compile_descriptors(dir.path(), None).map(|descriptors| {
            let (descriptor, digest) = &descriptors[0];
            (descriptors.len(), descriptor.architecture.clone(), digest.clone())
        });
        let compiled = compiled.as_ref().map(|(count, architecture, digest)| (*count, architecture.as_str(), digest.as_deref()))
            .map_err(String::as_str);
        assert_eq!(compiled, expected, "{case}");
    }
}

#[test]
fn compile_ahead_refuses_a_tampered_extractor() {
    let dir = tempfile::tempdir().unwrap();
    extractor_package(dir.path(), None);
    fs::write(dir.path().join("prefill_b.onnx"), "prefilL").unwrap();
    assert_eq!(
        compile_descriptors(dir.path(), None).map(|_| ()),
        Err("prefill_b.onnx does not match its pinned sha256".to_string()),
    );
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn judge_package(root: &Path, name: &str, template_sha256: &str, default_confidence: f64) -> PathBuf {
    let dir = root.join(name);
    fs::create_dir_all(&dir).unwrap();
    let table = serde_json::to_vec(&json!({"default_confidence": default_confidence, "entries": []})).unwrap();
    fs::write(dir.join(STUB_JUDGE_TABLE_NAME), &table).unwrap();
    let manifest = json!({"schema_version": JUDGE_MANIFEST_SCHEMA_VERSION, "architecture": STUB_JUDGE_ARCHITECTURE,
        "prompt_format": "judge-prompt-v1", "template_sha256": template_sha256,
        "files_sha256": {STUB_JUDGE_TABLE_NAME: sha(&table)}});
    fs::write(dir.join(JUDGE_MANIFEST_NAME), serde_json::to_vec(&manifest).unwrap()).unwrap();
    dir
}

fn write_record(directory: &Path, kind: &str) {
    let files = regular_files_under(directory).unwrap().into_iter().map(|path| {
        let bytes = fs::read(directory.join(&path)).unwrap();
        PinnedFile { path, sha256: sha(&bytes), bytes: i64::try_from(bytes.len()).unwrap() }
    }).collect();
    let digest = "a".repeat(64);
    let record = InstalledModelPackage::new("compile-probe", kind, "onnx", &digest,
        &format!("tiny-entry/q4-s42/best@{digest}"), files).unwrap();
    fs::write(directory.join(INSTALLED_PACKAGE_FILE), record.to_bytes()).unwrap();
}

#[test]
fn compile_descriptors_reads_the_install_record_kind() {
    let scratch = TempDir::new().unwrap();
    let root = fs::canonicalize(scratch.path()).unwrap();
    let (selector, template_digest) = test_package(&root);
    let judge = judge_package(&root, "judge", &template_digest, 0.4);
    write_record(&judge, "judge");
    let unknown = root.join("reranker");
    fs::create_dir_all(&unknown).unwrap();
    fs::write(unknown.join("model.onnx"), b"").unwrap();
    write_record(&unknown, "reranker");
    let rows: [(&str, PathBuf, Option<&Path>, Result<Vec<Option<String>>, String>); 3] = [
        ("judge with the finder selector", judge.clone(), Some(&selector), Ok(vec![Some(template_digest.clone())])),
        ("judge without a selector", judge.clone(), None,
            Err("a judge package needs the finder package installed first".into())),
        ("unknown kind", unknown, Some(&selector), Err("packages of kind reranker do not compile ahead".into())),
    ];
    for (name, directory, selector, expected) in rows {
        let digests = compile_descriptors(&directory, selector)
            .map(|descriptors| descriptors.into_iter().map(|(_, digest)| digest).collect::<Vec<_>>());
        assert_eq!(digests, expected, "row: {name}");
    }
}
