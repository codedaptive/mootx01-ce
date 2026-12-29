// codechi:test rit
//! commands/required_models/tests/install.rs — the install's placement directory and its fetch,
//! verify, reuse, release-payload and refusal paths.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use model_runtime_kit::ModelComputeUnit;
use moot_product_identity::settings::SettingValue;
use serde_json::{json, Value};

use super::list::{apple, PACKAGE_DIR};
use crate::commands::models::{CompilePackage, CompileReport};
use crate::commands::required_models::{compile_line, recall_compression_values, recall_key_outcomes, verify, Outcome, Package, RecallKeyOutcome};
use crate::test_support::required_models_fixture::{write, Fixture, FILES};

/// The install routine's placement directory is the installed share of the
/// installed binary, the directory the resolver reads from the CLI and from
/// a provider bundle beside it.
#[test]
fn required_model_placement_is_the_resolver_directory() {
    use moot_product_identity::installed_share::models_dir;
    use crate::commands::payload_dirs_beside::payload_dirs_beside;
    let binary = Path::new("/fixture-home/.mootx01/bin/mootx01");
    let bundle = Path::new("/fixture-home/.mootx01/bin/Mootx01DaemonProvider.app/Contents/MacOS/Mootx01DaemonProvider");
    assert_eq!(models_dir(binary), PathBuf::from("/fixture-home/.mootx01/share/mootx01/models"));
    assert_eq!(models_dir(bundle), models_dir(binary));
    assert_eq!(payload_dirs_beside(binary).last(), Some(&models_dir(binary)));
}

#[test]
fn required_model_fetch_verify_and_reuse() {
    let fixture = Fixture::new("fetch");
    let installer = fixture.installer(Vec::new());
    assert_eq!(installer.ensure(&fixture.package),
        Outcome::Installed { id: "demo-model".into(), source: "demo-model.tar.gz".into() });
    assert_eq!(fixture.fetch_count(), 1);
    assert_eq!(verify(&fixture.package, &fixture.models.join("demo-model")), None);

    assert_eq!(installer.ensure(&fixture.package), Outcome::Unchanged { id: "demo-model".into() });
    assert_eq!(fixture.fetch_count(), 1, "a matching installed copy must not be fetched again");

    std::fs::write(fixture.models.join("demo-model/vocab.txt"), "tampered").unwrap();
    assert_eq!(installer.ensure(&fixture.package),
        Outcome::Installed { id: "demo-model".into(), source: "demo-model.tar.gz".into() });
    assert_eq!(fixture.fetch_count(), 2);

    let wrong = Package { id: "other-model".into(), sha256: "0".repeat(64), ..fixture.package.clone() };
    match installer.ensure(&wrong) {
        Outcome::Refused { id, reason } => {
            assert_eq!(id, "other-model");
            assert!(reason.contains("differs from the list's"), "{reason}");
        }
        other => panic!("a sha256 mismatch must be refused, got {other:?}"),
    }
    assert!(!fixture.models.join("other-model").exists());
    let leftovers: Vec<_> = std::fs::read_dir(&fixture.models).unwrap()
        .filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.starts_with('.')).collect();
    assert!(leftovers.is_empty(), "temporaries left: {leftovers:?}");
}

#[cfg(unix)]
#[test]
fn a_payload_holding_a_symlink_is_refused_and_nothing_is_placed() {
    let fixture = Fixture::new("payload-link");
    let payload = fixture.root.join("payload/share/mootx01/models");
    write(FILES, &payload.join("demo-model"));
    std::os::unix::fs::symlink("/etc/hosts", payload.join("demo-model/extra.json")).unwrap();
    match fixture.installer(vec![payload]).ensure(&fixture.package) {
        Outcome::Refused { reason, .. } => assert!(reason.contains("symlink"), "{reason}"),
        other => panic!("a payload with a symlink must be refused, got {other:?}"),
    }
    assert_eq!(fixture.fetch_count(), 0);
    assert!(!fixture.models.join("demo-model").exists());
}

#[test]
fn required_model_from_the_release_payload() {
    let fixture = Fixture::new("payload");
    let payload = fixture.root.join("payload/share/mootx01/models");
    write(FILES, &payload.join("demo-model"));
    assert_eq!(fixture.installer(vec![payload]).ensure(&fixture.package),
        Outcome::Installed { id: "demo-model".into(), source: "the release payload".into() });
    assert_eq!(fixture.fetch_count(), 0);

    let other = Fixture::new("payload-bad");
    let bad = other.root.join("payload/share/mootx01/models");
    write(&[("vocab.txt", "stale"), ("Demo.aimodel/main.mlirb", "weights"), ("Demo.aimodel/metadata.json", "{}")], &bad.join("demo-model"));
    assert_eq!(other.installer(vec![bad]).ensure(&other.package),
        Outcome::Installed { id: "demo-model".into(), source: "demo-model.tar.gz".into() });
    assert_eq!(other.fetch_count(), 1);
}

const ENABLED_WRITTEN: &str = "recall_compression.enabled set to true";
const ENABLED_KEPT: &str = "recall_compression.enabled already set; left as is";
const MODEL_WRITTEN: &str = "recall_compression.model set to mbert";
const MODEL_KEPT: &str = "recall_compression.model already set; left as is";
const VERSION: &str = "recall_compression.version set to models-llmlingua2-mbert-v1";
const PRECISION: &str = "recall_compression.precision set to fp16";
const COREAI: &str = "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel";
const TOKENIZER_WRITTEN: &str = "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json";
const TOKENIZER_KEPT: &str = "recall_compression.tokenizer_json already set; left as is";
const BUDGET: &str = "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken";

#[test]
fn recall_key_outcomes_cases() {
    let values = recall_compression_values(&apple(), Path::new(PACKAGE_DIR));
    let all_written = [ENABLED_WRITTEN, MODEL_WRITTEN, VERSION, PRECISION, COREAI, TOKENIZER_WRITTEN, BUDGET];
    let enabled_kept = [ENABLED_KEPT, MODEL_WRITTEN, VERSION, PRECISION, COREAI, TOKENIZER_WRITTEN, BUDGET];
    let cases: [(&str, Option<Value>, [&str; 7]); 9] = [
        ("no config", None, all_written),
        ("empty object", Some(json!({})), all_written),
        ("enabled true", Some(json!({"recall_compression": {"enabled": true}})), enabled_kept),
        ("enabled false", Some(json!({"recall_compression": {"enabled": false}})), enabled_kept),
        ("enabled string", Some(json!({"recall_compression": {"enabled": "true"}})), enabled_kept),
        ("profile-only enabled", Some(json!({"recall_compression": {"profiles": {"mbert": {"enabled": false}}}})), all_written),
        ("top-level model", Some(json!({"recall_compression": {"model": "xlmr"}})),
            [ENABLED_WRITTEN, MODEL_KEPT, VERSION, PRECISION, COREAI, TOKENIZER_WRITTEN, BUDGET]),
        ("profile tokenizer", Some(json!({"recall_compression": {"profiles": {"mbert": {"tokenizer_json": "/t"}}}})),
            [ENABLED_WRITTEN, MODEL_WRITTEN, VERSION, PRECISION, COREAI, TOKENIZER_KEPT, BUDGET]),
        ("enabled null", Some(json!({"recall_compression": {"enabled": null}})), enabled_kept),
    ];
    for (name, root, expected) in cases {
        let outcomes = recall_key_outcomes(root.as_ref(), &values);
        let lines: Vec<String> = outcomes.iter().map(RecallKeyOutcome::line).collect();
        assert_eq!(lines, expected, "{name}");
        if expected[0] == ENABLED_WRITTEN {
            assert_eq!(outcomes[0], RecallKeyOutcome::Written { key: "enabled".into(), value: SettingValue::Bool(true) }, "{name}");
        }
    }
}

#[test]
fn compile_line_compiles_only_an_encoder_in_place() {
    let refused = Outcome::Refused { id: "arctic-embed-s-w60".into(), reason: "bad".into() };
    let unchanged = |id: &str| Outcome::Unchanged { id: id.into() };
    let all = ModelComputeUnit::ALL.to_vec();
    let rows: Vec<(&str, Outcome, bool, &str, Vec<(PathBuf, Option<PathBuf>, Vec<ModelComputeUnit>)>)> = vec![
        ("unchanged span encoder", unchanged("arctic-embed-s-w60"), true,
            "✓ arctic-embed-s-w60: already installed and verified; compile: arctic-embed-s-w60 on cpu: compiled",
            vec![(PathBuf::from("/m/models/arctic-embed-s-w60"), None, all.clone())]),
        ("installed pair scorer", Outcome::Installed { id: "ms-marco-minilm-l6-cross-v1".into(), source: "the release payload".into() }, true,
            "✓ ms-marco-minilm-l6-cross-v1: installed from the release payload; compile: arctic-embed-s-w60 on cpu: compiled",
            vec![(PathBuf::from("/m/models/ms-marco-minilm-l6-cross-v1"), None, all.clone())]),
        ("unchanged minilm span encoder", unchanged("minilm-l6-v2-w60"), true,
            "✓ minilm-l6-v2-w60: already installed and verified; compile: arctic-embed-s-w60 on cpu: compiled",
            vec![(PathBuf::from("/m/models/minilm-l6-v2-w60"), None, all.clone())]),
        ("not an encoder", unchanged("llmlingua2-mbert-v1"), true, "✓ llmlingua2-mbert-v1: already installed and verified", vec![]),
        ("refused span encoder", refused, true, "✗ arctic-embed-s-w60: refused, bad", vec![]),
        ("no compile", unchanged("arctic-embed-s-w60"), false, "✓ arctic-embed-s-w60: already installed and verified", vec![]),
    ];
    for (name, outcome, compiles, expected, expected_calls) in rows {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&calls);
        let compile: CompilePackage = Box::new(move |directory: &Path, selector: Option<&Path>, units: &[ModelComputeUnit]| {
            seen.borrow_mut().push((directory.to_path_buf(), selector.map(Path::to_path_buf), units.to_vec()));
            CompileReport { lines: vec!["arctic-embed-s-w60 on cpu: compiled".into()] }
        });
        let compile = compiles.then_some(&compile);
        assert_eq!(compile_line(&outcome, Path::new("/m/models"), compile), expected, "{name}");
        assert_eq!(*calls.borrow(), expected_calls, "{name}");
    }
}
