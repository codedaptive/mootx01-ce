//! `model_notices::place` puts THIRD_PARTY_MODEL_NOTICES.txt from a release
//! payload into the models directory, and the required-model step places it
//! beside the packages it installs.
//!
//! Integration kind: real files in scratch directories and a tar subprocess.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

use std::fs;
use std::process::Command;

use mootx01_cli::commands::model_notices::place;
use mootx01_cli::commands::payload_dirs_beside::payload_dirs_beside;
use mootx01_cli::commands::payload_file_outcome::PayloadFileOutcome;
use mootx01_cli::commands::required_models::{install_required_models_with, verify};
use mootx01_cli::commands::shipped_models_manifest;
use mootx01_cli::test_support::required_models_fixture::{write, Fixture, FILES};
use mootx01_cli::test_support::ScratchDir;
use serde_json::{json, Value};

#[test]
fn place_model_notices() {
    // name, payload bytes, installed bytes, own directory listed first, outcome, final bytes
    let cases: &[(&str, Option<&[u8]>, Option<&[u8]>, bool, PayloadFileOutcome, Option<&[u8]>)] = &[
        ("fresh install", Some(b"release notices\n"), None, false, PayloadFileOutcome::Placed, Some(b"release notices\n")),
        ("upgrade older notices", Some(b"release notices\n"), Some(b"old notices\n"), false, PayloadFileOutcome::Placed, Some(b"release notices\n")),
        ("same bytes", Some(b"release notices\n"), Some(b"release notices\n"), false, PayloadFileOutcome::Unchanged, Some(b"release notices\n")),
        ("no source or installed notices", None, None, false, PayloadFileOutcome::Missing, None),
        ("no source but installed notices", None, Some(b"old notices\n"), false, PayloadFileOutcome::Unchanged, Some(b"old notices\n")),
        ("own directory skipped", Some(b"release notices\n"), Some(b"old notices\n"), true, PayloadFileOutcome::Placed, Some(b"release notices\n")),
    ];
    for (name, payload_bytes, installed_bytes, own_first, expected, final_bytes) in cases {
        let root = ScratchDir::new("model-notices");
        let models = root.join("prefix/share/mootx01/models");
        let payload = root.join("payload/share/mootx01/models");
        let target = models.join("THIRD_PARTY_MODEL_NOTICES.txt");
        fs::create_dir_all(&payload).unwrap();
        if let Some(bytes) = payload_bytes {
            fs::write(payload.join("THIRD_PARTY_MODEL_NOTICES.txt"), bytes).unwrap();
        }
        if let Some(bytes) = installed_bytes {
            fs::create_dir_all(&models).unwrap();
            fs::write(&target, bytes).unwrap();
        }
        let payload_dirs = if *own_first { vec![models.clone(), payload] } else { vec![payload] };
        assert_eq!(&place(&models, &payload_dirs), expected, "{name}: outcome");
        match final_bytes {
            Some(bytes) => assert_eq!(fs::read(&target).unwrap(), *bytes, "{name}: target bytes"),
            None => assert!(!target.exists(), "{name}: target must be absent"),
        }
        if *name == "no source or installed notices" {
            assert!(!models.exists(), "{name}: models directory created");
        }
    }
}

#[cfg(unix)]
#[test]
fn symlinked_binary_finds_payload_beside_real_binary() {
    let root = ScratchDir::new("symlinked-model-notices");
    let binary = root.join("real/bin/mootx01");
    let payload = root.join("real/bin/share/mootx01/models");
    let link = root.join("link/bin/mootx01");
    let models = root.join("prefix/share/mootx01/models");
    fs::create_dir_all(&payload).unwrap();
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    fs::write(&binary, b"binary").unwrap();
    fs::write(payload.join("THIRD_PARTY_MODEL_NOTICES.txt"), b"release notices\n").unwrap();
    std::os::unix::fs::symlink(&binary, &link).unwrap();

    assert_eq!(place(&models, &payload_dirs_beside(&link)), PayloadFileOutcome::Placed);
    assert_eq!(fs::read(models.join("THIRD_PARTY_MODEL_NOTICES.txt")).unwrap(), b"release notices\n");
}

/// The step places the notices file beside the packages: an install from a
/// payload without it has none, and an upgrade from a payload carrying it
/// places it beside the package already installed.
#[test]
fn required_model_step_places_the_notices_from_a_payload() {
    let fixture = Fixture::new("step-notices");
    let notices = fixture.models.join("THIRD_PARTY_MODEL_NOTICES.txt");
    let first = fixture.root.join("first/share/mootx01/models");
    write(FILES, &first.join("demo-model"));
    assert!(install_required_models_with(&fixture.installer(vec![first]), std::slice::from_ref(&fixture.package), &fixture.root.join("settings"), None));
    assert_eq!(verify(&fixture.package, &fixture.models.join("demo-model")), None);
    assert!(!notices.exists(), "a payload without notices must place none");

    let second = fixture.root.join("second/share/mootx01/models");
    write(FILES, &second.join("demo-model"));
    write(&[("THIRD_PARTY_MODEL_NOTICES.txt", "Arctic Embed S: Apache-2.0\n")], &second);
    assert!(install_required_models_with(&fixture.installer(vec![second]), std::slice::from_ref(&fixture.package), &fixture.root.join("settings"), None));
    assert_eq!(std::fs::read(&notices).unwrap(), b"Arctic Embed S: Apache-2.0\n");
    assert_eq!(verify(&fixture.package, &fixture.models.join("demo-model")), None);
    assert_eq!(fixture.fetch_count(), 0);
}

#[test]
fn install_required_models_writes_recall_compression() {
    let files = [
        ("COL-small-onnx-fp16-digits-r1_l512.onnx", "model"),
        ("COL-small-onnx-fp16-digits.weights", "weights"),
        ("tokenizer.json", "tokenizer"),
        ("cl100k_base.tiktoken", "budget tokenizer"),
    ];
    let pins = [
        ("COL-small-onnx-fp16-digits-r1_l512.onnx", false),
        ("COL-small-onnx-fp16-digits.weights", false),
        ("tokenizer.json", false),
        ("cl100k_base.tiktoken", false),
    ];
    let child_row = std::env::var("MOOTX01_RECALL_COMPRESSION_INSTALL_CHILD").ok();
    let mut failures = Vec::new();
    for name in ["no config", "enabled false", "enabled string", "profile enabled", "preserved keys", "all keys already set", "recall_compression is not an object"] {
        if child_row.as_deref().is_some_and(|row| row != name) { continue; }
        if child_row.is_none() && matches!(name, "all keys already set" | "recall_compression is not an object") {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["install_required_models_writes_recall_compression", "--exact", "--nocapture", "--test-threads=1"])
                .env("MOOTX01_RECALL_COMPRESSION_INSTALL_CHILD", name)
                .output().unwrap();
            let stdout = String::from_utf8(output.stdout).unwrap();
            assert!(output.status.success(), "{name}: child failed: {stdout}\n{}", String::from_utf8_lossy(&output.stderr));
            let lines: Vec<_> = stdout.lines().filter(|line| line.starts_with("  recall_compression.") || line.starts_with("  ✗ recall_compression:")).collect();
            let expected: &[&str] = match name {
                "all keys already set" => &[
                    "  recall_compression.enabled already set; left as is",
                    "  recall_compression.model already set; left as is",
                    "  recall_compression.version already set; left as is",
                    "  recall_compression.onnx_model already set; left as is",
                    "  recall_compression.tokenizer_json already set; left as is",
                    "  recall_compression.budget_tokenizer already set; left as is",
                ],
                _ => &["  ✗ recall_compression: the settings could not be written: config.json recall_compression is not a JSON object"],
            };
            assert_eq!(lines, expected, "{name}: stdout: {stdout}");
            continue;
        }
        let result = std::panic::catch_unwind(|| {
            let fixture = Fixture::with_package(
                name, "llmlingua2-mbert-v1", "linux", "models-llmlingua2-mbert-v1",
                "llmlingua2-mbert-v1-onnx.tar.gz", &files, &pins,
            );
            let payload = fixture.root.join("payload/share/mootx01/models");
            write(&files, &payload.join("llmlingua2-mbert-v1"));
            let settings = fixture.root.join("settings");
            let p = fixture.models.join("llmlingua2-mbert-v1");
            let onnx = p.join("COL-small-onnx-fp16-digits-r1_l512.onnx");
            let tokenizer = p.join("tokenizer.json");
            let budget = p.join("cl100k_base.tiktoken");
            let cases = [
                ("no config", None, json!({"recall_compression": {
                    "enabled": true, "model": "mbert", "version": "models-llmlingua2-mbert-v1",
                    "onnx_model": onnx, "tokenizer_json": tokenizer, "budget_tokenizer": budget
                }})),
                ("enabled false", Some(json!({"recall_compression": {"enabled": false}})), json!({"recall_compression": {
                    "enabled": false, "model": "mbert", "version": "models-llmlingua2-mbert-v1",
                    "onnx_model": onnx, "tokenizer_json": tokenizer, "budget_tokenizer": budget
                }})),
                ("enabled string", Some(json!({"recall_compression": {"enabled": "true"}})), json!({"recall_compression": {
                    "enabled": "true", "model": "mbert", "version": "models-llmlingua2-mbert-v1",
                    "onnx_model": onnx, "tokenizer_json": tokenizer, "budget_tokenizer": budget
                }})),
                ("profile enabled", Some(json!({"recall_compression": {"profiles": {"mbert": {"enabled": false}}}})), json!({"recall_compression": {
                    "profiles": {"mbert": {"enabled": false}}, "enabled": true, "model": "mbert", "version": "models-llmlingua2-mbert-v1",
                    "onnx_model": onnx, "tokenizer_json": tokenizer, "budget_tokenizer": budget
                }})),
                ("preserved keys", Some(json!({"other": "keep", "recall_compression": {
                    "model": "xlmr", "profiles": {"mbert": {"tokenizer_json": "/custom/tokenizer.json"}}
                }})), json!({"other": "keep", "recall_compression": {
                    "model": "xlmr", "profiles": {"mbert": {"tokenizer_json": "/custom/tokenizer.json"}},
                    "enabled": true, "version": "models-llmlingua2-mbert-v1", "onnx_model": onnx, "budget_tokenizer": budget
                }})),
                ("all keys already set", Some(json!({"recall_compression": {
                    "enabled": true, "model": "a", "version": "b", "onnx_model": "c", "tokenizer_json": "d", "budget_tokenizer": "e"
                }})), json!({"recall_compression": {
                    "enabled": true, "model": "a", "version": "b", "onnx_model": "c", "tokenizer_json": "d", "budget_tokenizer": "e"
                }})),
                ("recall_compression is not an object", Some(json!({"recall_compression": 7})), json!({"recall_compression": 7})),
            ];
            let (_, initial, expected) = cases.into_iter().find(|(case, _, _)| *case == name).unwrap();
            let initial_bytes = initial.map(|initial| serde_json::to_vec(&initial).unwrap());
            if let Some(bytes) = &initial_bytes {
                fs::create_dir_all(&settings).unwrap();
                fs::write(settings.join("config.json"), bytes).unwrap();
            }
            assert!(install_required_models_with(&fixture.installer(vec![payload]), std::slice::from_ref(&fixture.package), &settings, None), "{name}: install");
            assert_eq!(fixture.fetch_count(), 0, "{name}: fetch count");
            let actual_bytes = fs::read(settings.join("config.json")).unwrap();
            if child_row.is_some() { assert_eq!(Some(&actual_bytes), initial_bytes.as_ref(), "{name}: config bytes"); }
            let actual: Value = serde_json::from_slice(&actual_bytes).unwrap();
            assert_eq!(actual, expected, "{name}: config");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn shipped_models_manifest_is_placed_from_the_payload() {
    let manifest: &[u8] = br#"{"schema_version":1,"packages":[]}"#;
    let older: &[u8] = br#"{"schema_version":1,"packages":[{"id":"old"}]}"#;
    let rows: [(&str, Option<&[u8]>, Option<&[u8]>, PayloadFileOutcome, &str, Option<&[u8]>); 4] = [
        ("fresh place", Some(manifest), None, PayloadFileOutcome::Placed, "✓ models.json: placed from the release payload", Some(manifest)),
        ("older replaced", Some(manifest), Some(older), PayloadFileOutcome::Placed, "✓ models.json: placed from the release payload", Some(manifest)),
        ("same bytes", Some(manifest), Some(manifest), PayloadFileOutcome::Unchanged, "✓ models.json: already in place", Some(manifest)),
        ("no payload", None, None, PayloadFileOutcome::Missing, "! models.json: not placed, no release payload carries it", None),
    ];
    for (name, payload_bytes, installed_bytes, expected, line, final_bytes) in rows {
        let root = ScratchDir::new("shipped-models-manifest");
        let models = root.join("prefix/share/mootx01/models");
        let payload = root.join("payload/share/mootx01/models");
        let target = root.join("prefix/share/mootx01/models.json");
        fs::create_dir_all(&payload).unwrap();
        if let Some(bytes) = payload_bytes { fs::write(root.join("payload/share/mootx01/models.json"), bytes).unwrap(); }
        if let Some(bytes) = installed_bytes {
            fs::create_dir_all(&models).unwrap();
            fs::write(&target, bytes).unwrap();
        }
        let placement = shipped_models_manifest::place(&models, &[models.clone(), payload]);
        assert_eq!(placement.line("models.json", ""), line, "{name}: line");
        assert_eq!(placement, expected, "{name}: outcome");
        match final_bytes {
            Some(bytes) => assert_eq!(fs::read(&target).unwrap(), bytes, "{name}: target bytes"),
            None => assert!(!target.exists(), "{name}: target must be absent"),
        }
    }
}
