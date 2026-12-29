// codechi:test zit
use fact_extraction_kit_providers::fact_judge_runtime::descriptor;
use fact_extraction_kit_providers::onnx_arctic_selector_files;
use fact_extraction_kit_providers::selector_package::{installed_template_library, FINDERS_V1_REFUSAL, GLICLASS_V1_REFUSAL};
use fact_extraction_kit_providers::test_support::OnnxSelectorFolder;
use fact_extraction_kit_providers::FactJudgePackage;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

use super::support::{conformance, package, package_vector};

/// `installed_template_library` loads the library the package's selector
/// uses: the finder package's verified library, an Arctic package's
/// `templates/` under its `template_sha256`; a v1 GLiClass package and a v1
/// finder package are refused by name, an unknown architecture refused. `mootx01 upgrade` re-projects
/// stored facts against it. The Swift twin is
/// `FactFinderPackageConformanceTests.installedLibraryFollowsThePackagesSelector`.
#[test]
fn installed_template_library_follows_the_packages_selector() {
    let finders = package(&[], "gliclass-onnx");
    let library = installed_template_library(finders.path()).unwrap();
    assert_eq!(library.templates.keys().collect::<Vec<_>>(), ["age", "birthday", "event", "purchase"]);
    assert_eq!(library.digest, package_vector()["manifest"]["template_sha256"].as_str().unwrap());

    let arctic = tempfile::tempdir().unwrap();
    std::fs::create_dir(arctic.path().join("templates")).unwrap();
    let age = std::fs::read_to_string(conformance().join("template_projection_v2_templates/age.json")).unwrap();
    std::fs::write(arctic.path().join("templates/age.json"), &age).unwrap();
    let file_sha = format!("{:x}", sha2::Sha256::digest(age.as_bytes()));
    let identity = format!("{:x}", sha2::Sha256::digest(format!("age.json\t{file_sha}\n").as_bytes()));
    let write = |value: Value| std::fs::write(arctic.path().join("selector_manifest.json"), serde_json::to_vec(&value).unwrap()).unwrap();
    let manifest_with = |sha: &str, diagnostic: bool, labels: &[&str]| json!({"schema_version": 1,
        "architecture": "arctic-cls-multihead-v1", "diagnostic_only": diagnostic,
        "head_order": ["categories"], "heads": {"categories": {"kind": "multilabel", "labels": labels}},
        "template_sha256": sha, "template_files_sha256": {"age.json": file_sha},
        "template_identity_format": "filename-tab-sha256-newline-v1"});
    let arctic_manifest = |sha: &str, diagnostic: bool| manifest_with(sha, diagnostic, &["age"]);
    write(arctic_manifest(&identity, false));
    let library = installed_template_library(arctic.path()).unwrap();
    assert_eq!(library.templates.keys().collect::<Vec<_>>(), ["age"]);
    assert_eq!(library.digest, identity);
    // Refused exactly where the product refuses the package: a template
    // identity that does not match its bytes, or a diagnostic package.
    write(arctic_manifest(&"0".repeat(64), false));
    assert!(installed_template_library(arctic.path()).is_err());
    write(arctic_manifest(&identity, true));
    assert!(installed_template_library(arctic.path()).is_err());
    // A category head that does not name exactly the templates, or names a
    // template twice (Swift and serve both refuse duplicate labels).
    write(manifest_with(&identity, false, &["age", "residence"]));
    assert!(installed_template_library(arctic.path()).is_err());
    write(manifest_with(&identity, false, &["age", "age"]));
    assert!(installed_template_library(arctic.path()).is_err());
    // A head order that does not name exactly the heads, a head of an unknown
    // kind, and a threshold outside (0, 1).
    let mut bad = arctic_manifest(&identity, false);
    bad["head_order"] = json!(["categories", "missing"]);
    write(bad);
    assert!(installed_template_library(arctic.path()).is_err());
    let mut bad = arctic_manifest(&identity, false);
    bad["heads"]["extra"] = json!({"kind": "regression", "labels": ["x"]});
    bad["head_order"] = json!(["categories", "extra"]);
    write(bad);
    assert!(installed_template_library(arctic.path()).is_err());
    let mut bad = arctic_manifest(&identity, false);
    bad["threshold"] = json!(1.5);
    write(bad);
    assert!(installed_template_library(arctic.path()).is_err());
    std::fs::write(arctic.path().join("templates/age.json"), format!("{age} ")).unwrap();
    write(arctic_manifest(&identity, false));
    assert!(installed_template_library(arctic.path()).is_err());

    write(json!({"architecture": "gliclass-template-selector-v1", "schema_version": 1}));
    assert_eq!(installed_template_library(arctic.path()).unwrap_err(), GLICLASS_V1_REFUSAL);
    write(json!({"architecture": "kgf-finders-v1", "schema_version": 2}));
    assert_eq!(installed_template_library(arctic.path()).unwrap_err(), FINDERS_V1_REFUSAL);
    write(json!({"architecture": "unknown-selector"}));
    assert_eq!(installed_template_library(arctic.path()).unwrap_err(), "unsupported selector architecture");
}

#[test]
fn a_judge_loads_against_a_finder_selector_library() {
    let finders = package(&[], "gliclass-onnx");
    let library = installed_template_library(finders.path()).unwrap();
    let judge = tempfile::tempdir().unwrap();
    let table = br#"{"default_confidence":0.25,"entries":[]}"#;
    std::fs::write(judge.path().join("stub_judge_table.json"), table).unwrap();
    let manifest = json!({"schema_version": 2, "architecture": "stub-judge-v1", "prompt_format": "stub",
        "template_sha256": library.digest, "files_sha256": {"stub_judge_table.json": format!("{:x}", Sha256::digest(table))}});
    std::fs::write(judge.path().join("judge_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    let package = FactJudgePackage::load(judge.path(), &library.digest).unwrap();
    let built = descriptor(&package).unwrap();
    assert_eq!((built.backend_abi.as_str(), built.estimated_peak_bytes), ("fact-judge-v1", built.installed_bytes));
}

fn receipt_files(directory: &Path) -> Vec<String> {
    std::fs::read_dir(directory).unwrap().flat_map(|entry| {
        let path = entry.unwrap().path();
        if path.is_dir() { receipt_files(&path) } else { vec![path.display().to_string()] }
    }).filter(|path| path.ends_with("export-receipt.json")).collect()
}

#[test]
fn a_selector_package_without_a_receipt_file_loads() {
    let finders = package(&[], "gliclass-onnx");
    let arctic = tempfile::tempdir().unwrap();
    let digest = OnnxSelectorFolder::default().write(arctic.path());
    std::fs::remove_file(arctic.path().join("model.onnx.export-receipt.json")).unwrap();
    let rows: [(&str, &Path, Result<usize, String>); 2] = [
        ("kgf-finders-v2", finders.path(), installed_template_library(finders.path()).map(|library| library.templates.len())),
        ("standalone arctic selector", arctic.path(), onnx_arctic_selector_files(arctic.path(), &digest).map(|files| {
            assert!(!files.iter().any(|file| file.ends_with("export-receipt.json")), "{files:?}");
            files.len()
        })),
    ];
    for (case, directory, loaded) in rows {
        assert_eq!(receipt_files(directory), Vec::<String>::new(), "{case}");
        assert!(loaded.is_ok(), "{case}: {loaded:?}");
    }
}
