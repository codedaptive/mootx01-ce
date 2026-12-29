// codechi:test rit
#[path = "../support/onnx_tarball.rs"]
mod onnx_tarball;
#[path = "../support/run_bounded.rs"]
mod run_bounded;
#[path = "../support/scratch.rs"]
mod scratch;

use onnx_tarball::tarball_of;
use run_bounded::run_bounded;
use scratch::ScratchDir;
use sha2::{Digest, Sha256};

#[test]
fn preference_fact_extraction_round_trip_refusals_and_policy_edit() {
    let root = ScratchDir::new("preference-fact-extraction");
    std::fs::create_dir_all(root.join("home")).unwrap();
    std::fs::create_dir_all(root.join("data")).unwrap();
    let estate = root.join("estate");
    let db = estate.to_str().unwrap();
    let run = |args: &[&str]| run_bounded(&root, args, false);

    for (args, expected) in [
        (vec!["preference", "get", "fact-extraction", "--db", db], "off\n"),
        (vec!["preference", "set", "fact-extraction", "on", "--db", db], "fact-extraction on\n"),
        (vec!["preference", "get", "fact-extraction", "--db", db], "on\n"),
    ] {
        let (status, stdout, stderr) = run(&args);
        assert!(status.success(), "{args:?}: {stderr}");
        assert_eq!(stdout, expected, "{args:?}");
    }
    let (status, stdout, stderr) = run(&["preference", "list", "--db", db]);
    assert!(status.success(), "{stderr}");
    assert_eq!(stdout.lines().next(), Some("fact-extraction on"));
    let (status, stdout, stderr) = run(&["preference", "set", "fact-extraction", "off", "--db", db]);
    assert!(status.success(), "{stderr}");
    assert_eq!(stdout, "fact-extraction off\n");
    for (args, expected) in [
        (vec!["preference", "set", "fact-extraction", "maybe", "--db", db],
         "invalid value 'maybe' for 'fact-extraction'; allowed: on, off\n"),
        (vec!["preference", "set", "feature_preference.fact-extraction",
              r#"{"taskId":"fact-extraction","enabled":true}"#, "--db", db],
         "invalid derivation: feature_preference.fact-extraction is set only through set_fact_extraction_enabled\n"),
    ] {
        let (status, stdout, stderr) = run(&args);
        assert!(!status.success(), "{args:?}");
        assert_eq!(stdout, "", "{args:?}");
        assert_eq!(stderr, expected, "{args:?}");
    }
    let (status, stdout, stderr) = run(&["preference", "get", "fact-extraction", "--db", db]);
    assert!(status.success(), "{stderr}");
    assert_eq!(stdout, "off\n");

    let row = || {
        let (status, stdout, stderr) = run(&["preference", "get", "feature_preference.fact-extraction", "--db", db]);
        assert!(status.success(), "{stderr}");
        serde_json::from_str::<serde_json::Value>(&stdout).unwrap()
    };
    let (status, _, stderr) = run(&["preference", "set", "feature_preference.fact-extraction",
        r#"{"taskId":"fact-extraction","enabled":false,"desiredQualityProfile":"high"}"#, "--db", db]);
    assert!(status.success(), "{stderr}");
    let stored = row();
    assert_eq!((&stored["enabled"], &stored["desiredQualityProfile"]), (&serde_json::json!(false), &serde_json::json!("high")));
    let (status, stdout, stderr) = run(&["preference", "set", "fact-extraction", "on", "--db", db]);
    assert!(status.success(), "{stderr}");
    assert_eq!(stdout, "fact-extraction on\n");
    let stored = row();
    assert_eq!((&stored["enabled"], &stored["desiredQualityProfile"]), (&serde_json::json!(true), &serde_json::json!("high")));
}

#[test]
fn preference_creation_notice_only_for_registered_estates() {
    use genius_locus_kit::{EstateBackend, EstateCatalog, EstateManifestEncryption, EstateRecord, EstateRecordKind};
    use genius_locus_kit_migrations::refresh_current_manifest;

    let mut failures = Vec::new();
    for (command, subcommand, kind, encryption, upgrade_sentence) in [
        ("preference", "list", EstateRecordKind::Registered, EstateManifestEncryption::Off, ""),
        ("preference", "list", EstateRecordKind::Registered, EstateManifestEncryption::Plaintext,
         " Run `mootx01 upgrade` at any time to encrypt it."),
        ("preference", "list", EstateRecordKind::Transient, EstateManifestEncryption::Off, ""),
        ("facts", "floor", EstateRecordKind::Registered, EstateManifestEncryption::Off, ""),
        ("facts", "floor", EstateRecordKind::Registered, EstateManifestEncryption::Plaintext,
         " Run `mootx01 upgrade` at any time to encrypt it."),
        ("facts", "floor", EstateRecordKind::Transient, EstateManifestEncryption::Off, ""),
    ] {
        let root = ScratchDir::new("off-creation-notice");
        std::fs::create_dir_all(root.join("home")).unwrap();
        std::fs::create_dir_all(root.join("data")).unwrap();
        let directory = root.join("work");
        let record = EstateRecord::with("work", &directory, kind, EstateBackend::Sqlite);
        refresh_current_manifest(&record, None, encryption, None, 1_700_000_000_123).unwrap();
        assert!(!record.database_path().exists());
        let (db, expected) = match kind {
            EstateRecordKind::Registered => {
                EstateCatalog::set_configuration_directory_override(Some(root.join("data/mootx01")));
                let registered = EstateCatalog::create()
                    .and_then(|mut catalog| catalog.register("work", &directory, EstateBackend::Sqlite));
                EstateCatalog::set_configuration_directory_override(None);
                registered.unwrap();
                ("work", format!("mootx01 {command}: created estate 'work' UNENCRYPTED at {}.{upgrade_sentence}\n", directory.display()))
            }
            EstateRecordKind::Transient => (directory.to_str().unwrap(), String::new()),
        };

        let (status, _, stderr) = run_bounded(&root, &[command, subcommand, "--db", db], false);
        let mut row = Vec::new();
        if !status.success() { row.push(format!("status {status}")); }
        if stderr != expected { row.push(format!("expected {expected:?}, got {stderr:?}")); }
        if !record.database_path().is_file() { row.push("database not created".into()); }
        if kind == EstateRecordKind::Registered {
            let (status, _, stderr) = run_bounded(&root, &[command, subcommand, "--db", db], false);
            if !status.success() { row.push(format!("reopen status {status}")); }
            if !stderr.is_empty() { row.push(format!("reopen expected empty stderr, got {stderr:?}")); }
        }
        if row.is_empty() { eprintln!("{command} {kind:?} {encryption:?}: passed"); }
        else { failures.push(format!("{command} {kind:?} {encryption:?}: {}", row.join(", "))); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn models_install_defaults_leaves_fact_extraction_unset() {
    let root = ScratchDir::new("preference-install-defaults");
    std::fs::create_dir_all(root.join("home")).unwrap();
    std::fs::create_dir_all(root.join("data")).unwrap();
    let source = root.join("source");
    std::fs::create_dir_all(&source).unwrap();
    let weights = "tiny-entry/q4-s42/best@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac";
    let receipt = format!(r#"{{"schema_version":1,"weights_id":"{weights}","prefill_tokens":1024,"measured_peak_bytes":4007839856}}"#);
    let files = [
        ("prefill_b.onnx", "prefill"), ("prefill_b.onnx.data", "prefill-data"),
        ("decode_b.onnx", "decode"), ("decode_b.onnx.data", "decode-data"),
        ("tokenizer.json", "{}"), ("export-receipt.json", receipt.as_str()),
    ];
    for (name, contents) in files {
        std::fs::write(source.join(name), contents).unwrap();
    }
    let (tarball, pinned) = tarball_of(&root, "extractor", &source);
    let pins: Vec<_> = pinned.iter()
        .map(|pin| serde_json::json!({"path": pin.path, "sha256": pin.sha256, "bytes": pin.bytes}))
        .collect();
    let manifest = root.join("models.json");
    std::fs::write(&manifest, serde_json::to_vec(&serde_json::json!({
        "schema_version": 1, "packages": [{"id": "fixture-extractor", "kind": "extractor", "runtime": "onnx",
        "url": format!("file://{}", tarball.display()), "sha256": format!("{:x}", Sha256::digest(std::fs::read(&tarball).unwrap())),
        "weights_id": weights, "files": pins, "default": true}]
    })).unwrap()).unwrap();
    let estate = root.join("estate");
    let db = estate.to_str().unwrap();
    let run = |args: &[&str]| run_bounded(&root, args, false);
    let (status, stdout, stderr) = run(&["preference", "get", "fact-extraction", "--db", db]);
    assert!(status.success(), "{stderr}");
    assert_eq!(stdout, "off\n");
    let (status, stdout, stderr) = run(&["models", "install", "--defaults", "--manifest", manifest.to_str().unwrap(), "--db", db]);
    assert!(status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("fixture-extractor: installed at "), "{stdout}");
    for (key, expected) in [("feature_preference.fact-extraction", "default\n"), ("fact-extraction", "off\n")] {
        let (status, stdout, stderr) = run(&["preference", "get", key, "--db", db]);
        assert!(status.success(), "{key}: {stderr}");
        assert_eq!(stdout, expected, "{key}");
    }
}
