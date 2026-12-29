// codechi:test rit
use super::*;
use crate::fact_judge_package::{FactJudgePackage, JUDGE_MANIFEST_NAME};
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactSourceAccess};
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeManager, RuntimeFailure};
use std::collections::BTreeMap;
use std::sync::Arc;
use model_runtime_kit::{ModelRuntimeBackendFactory, RuntimeHostPolicy};
use sha2::{Digest, Sha256};

#[test]
fn a_pinned_receipt_that_cannot_be_stat_is_listed_at_size_zero() {
    use model_runtime_kit::ModelAsset;
    let path = std::path::Path::new("/judge/export-receipt.json");
    let pin = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let rows: [(&str, Option<&str>, Option<u64>, Option<&[u8]>, Result<Option<ModelAsset>, RuntimeFailure>); 6] = [
        ("pinned stat failure", Some(pin), None, None,
            Ok(Some(ModelAsset::new("judge/export-receipt.json", "/judge/export-receipt.json", pin, 0)))),
        ("pinned unreadable", Some(pin), Some(12), None,
            Ok(Some(ModelAsset::new("judge/export-receipt.json", "/judge/export-receipt.json", pin, 12)))),
        ("pinned tampered", Some(pin), Some(3), Some(b"bad"), Err(RuntimeFailure::AssetMismatch)),
        ("pinned matching", Some(pin), Some(3), Some(b"abc"),
            Ok(Some(ModelAsset::new("judge/export-receipt.json", "/judge/export-receipt.json", pin, 3)))),
        ("unpinned readable", None, Some(3), Some(b"abc"),
            Ok(Some(ModelAsset::new("judge/export-receipt.json", "/judge/export-receipt.json",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", 3)))),
        ("unpinned unreadable", None, None, None, Ok(None)),
    ];
    for (case, pin, size, bytes, expected) in rows {
        assert_eq!(super::receipt_asset::receipt_asset(path, pin, size, bytes), expected, "{case}");
    }
}

struct JudgeFactory(Arc<FactJudgeBackendRegistry>);
impl ModelRuntimeBackendFactory for JudgeFactory {
    fn load(&self, descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        self.0.backend(descriptor)
    }
}

/// A stub judge package: every candidate at 0.25, `sea` at 0.75. Its manifest
/// names `digest` as its `template_sha256`, and `load` expects that same digest.
fn stub_package(root: &std::path::Path, digest: &str) -> FactJudgePackage {
    std::fs::create_dir_all(root).unwrap();
    let table = br#"{"default_confidence":0.25,"entries":[{"template":"sea","fields":{},"confidence":0.75}]}"#;
    std::fs::write(root.join(crate::fact_judge_package::STUB_JUDGE_TABLE_NAME), table).unwrap();
    let manifest = serde_json::json!({"schema_version":2,"architecture":"stub-judge-v1","prompt_format":"stub",
        "template_sha256":digest,"files_sha256":{"stub_judge_table.json":format!("{:x}", Sha256::digest(table))}});
    std::fs::write(root.join(JUDGE_MANIFEST_NAME), serde_json::to_vec(&manifest).unwrap()).unwrap();
    FactJudgePackage::load(root, digest).unwrap()
}

struct FailingLoadFactory(RuntimeFailure);
impl ModelRuntimeBackendFactory for FailingLoadFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(self.0.clone())
    }
}

fn assert_judge_load_failure(failure: RuntimeFailure, expected: FactExtractionError) {
    let root = std::env::temp_dir().join(format!("judge-load-failure-{}", uuid::Uuid::new_v4()));
    let package = stub_package(&root, "t");
    let descriptor = descriptor(&package).unwrap();
    let manager = Arc::new(ModelRuntimeManager::new(1 << 30, RuntimeHostPolicy::Inline,
        Arc::new(FailingLoadFactory(failure)), 60_000));
    let judge = RuntimeFactJudge::new(descriptor, manager, "test".into());
    let candidate = FactJudgeCandidate { template: "sea".into(), variant: None, fields: BTreeMap::new() };
    assert_eq!(judge.score(&candidate, "span").as_ref(), Err(&expected));
    assert_eq!(judge.judge(&candidate, "span", &FactSourceAccess::LOCAL_ONLY).as_ref(), Err(&expected));
    std::fs::remove_dir_all(root).unwrap();
}

/// Swift twin: `judgeLoadFailureRetainsCategory`.
#[test]
fn judge_load_failure_retains_category() {
    let cases = [
        (RuntimeFailure::AssetMismatch,
         FactExtractionError::InferenceFailed("judge model: assetMismatch".into())),
        (RuntimeFailure::UnsupportedPackage,
         FactExtractionError::InferenceFailed("judge model: unsupportedPackage".into())),
        (RuntimeFailure::InferenceFailed,
         FactExtractionError::InferenceFailed("judge model: inferenceFailed".into())),
        (RuntimeFailure::UnavailableBackend,
         FactExtractionError::Unavailable("judge model: unavailableBackend".into())),
    ];
    for (failure, expected) in cases {
        assert_judge_load_failure(failure, expected);
    }
}

/// Swift twin: `FactJudgeRuntimeTests` "a judge scores through the runtime".
#[test]
fn a_judge_scores_through_the_runtime_and_loads_again_after_an_idle_unload() {
    let root = std::env::temp_dir().join(format!("judge-runtime-{}", uuid::Uuid::new_v4()));
    let package = stub_package(&root, "t");
    let descriptor = descriptor(&package).unwrap();
    assert_eq!(descriptor.estimated_peak_bytes, descriptor.installed_bytes, "a stub is charged its installed bytes");
    assert_eq!(descriptor.assets.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
        ["judge/judge_manifest.json", "judge/stub_judge_table.json"]);
    assert_eq!(descriptor.backend_abi, BACKEND_ABI);
    let registry = Arc::new(FactJudgeBackendRegistry::new());
    registry.register(package, &descriptor.package_id);
    let manager = Arc::new(ModelRuntimeManager::new(1 << 30, RuntimeHostPolicy::Inline, Arc::new(JudgeFactory(registry.clone())), 60_000));
    let judge = RuntimeFactJudge::new(descriptor.clone(), manager.clone(), "test".into());
    let sea = FactJudgeCandidate { template: "sea".into(), variant: None, fields: BTreeMap::new() };
    let other = FactJudgeCandidate { template: "other".into(), variant: Some("v".into()), fields: BTreeMap::from([("a".into(), "b".into())]) };
    assert_eq!(judge.score(&sea, "span").unwrap(), 0.75);
    assert_eq!(judge.score(&other, "span").unwrap(), 0.25);
    manager.release_idle(i64::MAX / 2);
    assert_eq!(judge.score(&sea, "span").unwrap(), 0.75, "an unloaded judge loads again from its loader");
    // Released at once when idle, and loaded again by the next score.
    judge.release_model();
    assert!(!manager.status(0).loaded_packages.contains(&descriptor.package_id));
    assert!(!manager.unload_if_idle(&descriptor.package_id), "nothing loaded: nothing to unload");
    assert_eq!(judge.score(&sea, "span").unwrap(), 0.75);
    let small = RuntimeFactJudge::new(descriptor.clone(),
        Arc::new(ModelRuntimeManager::new(1, RuntimeHostPolicy::Inline, Arc::new(JudgeFactory(registry)), 60_000)), "test".into());
    assert_eq!(small.score(&sea, "span"), Err(FactExtractionError::Unavailable("judge model: resourceDenied".into())));
    let _ = std::fs::remove_dir_all(&root);
}

/// Swift twin: FactJudgeRuntimeTests "the registry keeps each judge's template digest".
#[test]
fn the_registry_keeps_each_judges_template_digest() {
    let root = std::env::temp_dir().join(format!("judge-runtime-{}", uuid::Uuid::new_v4()));
    let package = stub_package(&root, "t");
    let descriptor = descriptor(&package).unwrap();
    let registry = FactJudgeBackendRegistry::new();
    registry.register(package, &descriptor.package_id);
    assert_eq!(registry.judge_template_sha256(&descriptor), Some("t".to_string()));
    let mut unregistered = descriptor.clone();
    unregistered.package_id = "unregistered".into();
    assert_eq!(registry.judge_template_sha256(&unregistered), None);
    // A later registration under the same id replaces the earlier digest.
    let replacement_root = std::env::temp_dir().join(format!("judge-runtime-{}", uuid::Uuid::new_v4()));
    let replacement = stub_package(&replacement_root, "u");
    registry.register(replacement, &descriptor.package_id);
    assert_eq!(registry.judge_template_sha256(&descriptor), Some("u".to_string()));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&replacement_root);
}

struct FailingJudge(std::sync::Mutex<Option<FactExtractionError>>);
impl FactJudge for FailingJudge {
    fn judge(&self, _: &FactJudgeCandidate, _: &str, _: &FactSourceAccess) -> Result<fact_extraction_kit::FactJudgment, FactExtractionError> {
        Err(self.0.lock().unwrap().take().unwrap())
    }
}

#[test]
fn classify_maps_a_judge_error_to_its_runtime_failure() {
    let candidate = FactJudgeCandidate { template: "sea".into(), variant: None, fields: BTreeMap::new() };
    let request = model_runtime_kit::ClassificationRequest { request_id: uuid::Uuid::new_v4(), text: Payload::text(&candidate, "span"),
        labels: vec![model_runtime_kit::RuntimeLabel { id: TRUE_LABEL.into(), text: TRUE_LABEL.into() }], multi_label: true,
        task_recipe: TASK_RECIPE.into(), limit: 1, deadline_millis: i64::MAX };
    let rows = [
        ("unavailable", FactExtractionError::Unavailable("cross-encoder judge: refused".into()), RuntimeFailure::ResourceDenied),
        ("invalid", FactExtractionError::InvalidRequest("cross-encoder judge: bad".into()), RuntimeFailure::InferenceFailed),
        ("inference", FactExtractionError::InferenceFailed("tensor".into()), RuntimeFailure::InferenceFailed),
    ];
    for (name, error, expected) in rows {
        let mut backend = FactJudgeRuntimeBackend::new(Arc::new(FailingJudge(std::sync::Mutex::new(Some(error)))));
        assert_eq!(backend.classify(&request, &std::sync::atomic::AtomicBool::new(false)).err(), Some(expected), "{name}");
    }
}

#[test]
fn compile_judge_gives_each_unit_its_outcome_or_the_descriptor_failure() {
    use model_runtime_kit::compile_ahead::{CompileOutcome, ModelUnitCompile};
    use model_runtime_kit::ModelComputeUnit::Cpu;
    let root = std::env::temp_dir().join(format!("judge-compile-{}", uuid::Uuid::new_v4()));
    let package = stub_package(&root, "t");
    let model = descriptor(&package).unwrap().package_id;
    let compiled = |outcome| Ok(vec![ModelUnitCompile { model: model.clone(), unit: Cpu, outcome }]);
    let rows = [
        ("the package's own digest compiles", "t", compiled(CompileOutcome::Compiled)),
        ("another digest fails admission", "u", compiled(CompileOutcome::Failed("unsupportedPackage".into()))),
    ];
    for (name, digest, expected) in rows {
        assert_eq!(compile_judge(&package, digest, &[Cpu], |_, _| {}), expected, "{name}");
    }
    std::fs::remove_file(root.join(crate::fact_judge_package::STUB_JUDGE_TABLE_NAME)).unwrap();
    assert_eq!(compile_judge(&package, "t", &[Cpu], |_, _| {}), Err(RuntimeFailure::AssetMismatch), "a listed file gone");
    let _ = std::fs::remove_dir_all(&root);
}

/// Swift twin: `FactJudgeRuntimeTests` charge table.
#[test]
fn descriptor_logs_one_line_when_a_model_judges_peak_is_below_installed() {
    let low = r#"{"schema_version":1,"measured_peak_bytes":1}"#;
    let rows: [(&str, bool, &str, Option<i64>, bool); 4] = [
        ("peak below installed", true, low, None, true),
        ("peak above installed", true, r#"{"schema_version":1,"measured_peak_bytes":1000000000}"#, Some(1_000_000_000), false),
        ("no peak", true, r#"{"schema_version":1}"#, None, false),
        ("stub with a low peak", false, low, None, false),
    ];
    for (case, model, receipt, peak, logs) in rows {
        let folder = format!("judge-charge-log-{}", uuid::Uuid::new_v4());
        let root = std::env::temp_dir().join(&folder);
        let mut package = stub_package(&root, "t");
        if model {
            package.architecture = "cross-encoder-judge-v2".into();
            package.runtime = Some("onnx".into());
        }
        std::fs::write(root.join("export-receipt.json"), receipt).unwrap();
        let mut logged: Vec<String> = Vec::new();
        let built = super::descriptor::descriptor_logging(&package, |line| logged.push(line.to_string()))
            .unwrap_or_else(|error| panic!("{case}: {error:?}"));
        let installed = built.installed_bytes;
        let line = format!("FactExtractionKit: judge {folder} export receipt measured_peak_bytes 1 is below installed {installed}; charging installed");
        assert_eq!(logged, if logs { vec![line] } else { vec![] }, "{case}");
        assert_eq!(built.estimated_peak_bytes, peak.unwrap_or(installed), "{case}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(unix)]
#[test]
fn a_tampered_judge_receipt_is_refused_and_a_missing_one_loads() {
    use model_runtime_kit::export_receipt::MAXIMUM_BYTES;
    let oversized = " ".repeat(usize::try_from(MAXIMUM_BYTES).unwrap() + 1);
    let rows: [(&str, Result<(), RuntimeFailure>); 4] = [
        ("missing", Ok(())),
        ("symlinked", Err(RuntimeFailure::UnsupportedPackage)),
        ("directory", Err(RuntimeFailure::UnsupportedPackage)),
        ("oversized", Err(RuntimeFailure::UnsupportedPackage)),
    ];
    for (case, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        let package = stub_package(dir.path(), "t");
        let receipt = dir.path().join("export-receipt.json");
        match case {
            "symlinked" => {
                std::fs::write(dir.path().join("target.json"), br#"{"schema_version":1,"measured_peak_bytes":9}"#).unwrap();
                std::os::unix::fs::symlink(dir.path().join("target.json"), &receipt).unwrap();
            }
            "directory" => std::fs::create_dir(&receipt).unwrap(),
            "oversized" => std::fs::write(&receipt, &oversized).unwrap(),
            _ => {}
        }
        let got = super::descriptor::descriptor_logging(&package, |_| {}).map(|_| ());
        assert_eq!(got, expected, "{case}");
    }
}
