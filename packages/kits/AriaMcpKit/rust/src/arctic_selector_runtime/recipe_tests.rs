// codechi:test rit
use super::super::file;
use super::{
    load_backend, load_member_backend, selected_library_digest, selected_recipe, selector_descriptor, selector_kind,
    standalone_selector, ManagedSelector, SelectorKind, SelectorPolicy, SelectorRuntime, StandaloneSelector,
};
use crate::test_scratch::ScratchDir;
use fact_extraction_kit::{FactExtractionError, FactSpanListSelector, FactTemplateFinding};
use fact_extraction_kit_providers::test_support::OnnxSelectorFolder;
use fact_extraction_kit_providers::OnnxArcticSelector;
use model_runtime_kit::{
    ClassificationRequest, ModelAsset, ModelPackageDescriptor, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure,
    RuntimeHostPolicy, RuntimeLabel, RuntimeReservation, RuntimeReserveRequest, RuntimeScore, RuntimeSession,
};

#[test]
fn manifest_architecture_picks_the_selector_kind() {
    let dir = ScratchDir::new("selector-kind");
    std::fs::create_dir_all(dir.path()).unwrap();
    let kind = |manifest: &str| {
        std::fs::write(dir.join("selector_manifest.json"), manifest).unwrap();
        selector_kind(dir.path())
    };
    assert_eq!(kind(r#"{"architecture":"arctic-cls-multihead-v1"}"#), Ok(SelectorKind::Arctic));
    assert_eq!(kind(r#"{"architecture":"kgf-finders-v2"}"#), Ok(SelectorKind::Finders));
    // kgf-finders-v1 is not a selectable architecture.
    assert_eq!(kind(r#"{"architecture":"kgf-finders-v1"}"#), Err(RuntimeFailure::UnsupportedPackage));
    // The GLiClass template-selector architecture is not selectable.
    assert_eq!(kind(r#"{"architecture":"gliclass-template-selector-v1"}"#), Err(RuntimeFailure::UnsupportedPackage));
    assert_eq!(kind(r#"{"architecture":"unknown-selector-v1"}"#), Err(RuntimeFailure::UnsupportedPackage));
    assert_eq!(kind(r#"{}"#), Err(RuntimeFailure::UnsupportedPackage));
}
#[test]
fn the_standalone_selector_is_charged_its_measured_receipt() {
    let rows: [(&str, Option<&[u8]>, Result<Option<i64>, RuntimeFailure>); 6] = [
        ("absent", None, Ok(None)),
        ("lab_only", Some(br#"{"schema_version":1,"lab_only":true}"#), Ok(None)),
        ("schema 2", Some(br#"{"schema_version":2,"measured_peak_bytes":300000000}"#), Ok(None)),
        ("valid", Some(br#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#), Ok(Some(300_000_000))),
        ("peak below installed", Some(br#"{"schema_version":1,"measured_peak_bytes":1}"#), Ok(None)),
        ("peak past the budget", Some(br#"{"schema_version":1,"measured_peak_bytes":4611686018427387904}"#), Err(RuntimeFailure::ResourceDenied)),
    ];
    for (label, text, expected) in rows {
        let dir = ScratchDir::new("selector-receipt");
        let digest = OnnxSelectorFolder::default().write(dir.path());
        let receipt = dir.join("model.onnx.export-receipt.json");
        std::fs::remove_file(&receipt).unwrap();
        let model_bytes: i64 = ["model.onnx", "selector.weights", "selector_manifest.json", "templates/age.json", "templates/birthday.json", "vocab.txt"]
            .iter().map(|name| std::fs::metadata(dir.join(name)).unwrap().len() as i64).sum();
        if let Some(text) = text {
            std::fs::write(&receipt, text).unwrap();
        }
        let installed = model_bytes + text.map_or(0, |t| t.len() as i64);
        let described = selector_descriptor(dir.path(), &digest);
        assert_eq!(described.as_ref().map(|d| (d.installed_bytes, d.estimated_peak_bytes)).map_err(Clone::clone),
            expected.map(|peak| (installed, peak.unwrap_or(installed))), "{label}");
        let Ok(descriptor) = described else { continue };
        let asset = descriptor.assets.iter().find(|a| a.name == "export-receipt.json");
        if text.is_some() {
            assert_eq!(asset.expect("receipt asset").path, receipt.display().to_string(), "{label}");
        } else {
            assert!(asset.is_none(), "{label}");
        }
        descriptor.validate_assets().unwrap();
        std::fs::write(dir.join("selector.weights"), 1.0f32.to_le_bytes()).unwrap();
        assert_ne!(selector_descriptor(dir.path(), &digest).unwrap().package_id, descriptor.package_id, "{label}");
    }
}
struct ArcticLoadFixture {
    directory: ScratchDir,
    template_digest: String,
}

impl ArcticLoadFixture {
    fn new() -> Self {
        let directory = ScratchDir::new("arctic-load-failure");
        let template_digest = OnnxSelectorFolder::default().write(directory.path());
        Self { directory, template_digest }
    }

    fn standalone_descriptor(&self) -> ModelPackageDescriptor {
        let descriptor = selector_descriptor(self.directory.path(), &self.template_digest).unwrap();
        descriptor.validate_assets().unwrap();
        descriptor
    }
}
fn member_descriptor(assets: Vec<ModelAsset>, weights: &str, precision: &str, backend_abi: &str) -> ModelPackageDescriptor {
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(),
        checkpoint_revision: assets.iter().find(|asset| asset.name == weights).expect("weights asset").sha256.clone(),
        tokenizer_hash: assets.iter().find(|a| a.name.contains("tokenizer")).map(|a| a.sha256.clone()).unwrap_or_default(),
        installed_bytes: assets.iter().map(|asset| asset.bytes).sum(), assets,
        architecture: "arctic-finder-member-v1".into(), precision: precision.into(), backend_abi: backend_abi.into(),
        adapter_version: "arctic-finder-member-v1".into(), supported_task_kinds: ["classification".into()].into(),
        languages: ["en".into()].into(), input_limit: 64 * 1024, output_limit: 0, estimated_peak_bytes: 300_000_000,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor.validate_assets().unwrap();
    descriptor
}

#[path = "support.rs"]
pub(super) mod support;
#[path = "managed_selector_find_on_tests.rs"]
mod managed_selector_find_on_tests;

#[test]
fn a_malformed_selector_package_is_asset_mismatch() {
    let rows: [(&str, fn(&ArcticLoadFixture) -> ModelPackageDescriptor); 6] = [
        ("manifest {}", |fixture| {
            let descriptor = fixture.standalone_descriptor();
            std::fs::write(fixture.directory.join("selector_manifest.json"), b"{}").unwrap();
            descriptor
        }),
        ("template age.json {}", |fixture| {
            let descriptor = fixture.standalone_descriptor();
            std::fs::write(fixture.directory.join("templates/age.json"), b"{}").unwrap();
            descriptor
        }),
        ("templates removed", |fixture| {
            let descriptor = fixture.standalone_descriptor();
            std::fs::remove_dir_all(fixture.directory.join("templates")).unwrap();
            descriptor
        }),
        ("templates a file", |fixture| {
            let descriptor = fixture.standalone_descriptor();
            std::fs::remove_dir_all(fixture.directory.join("templates")).unwrap();
            std::fs::write(fixture.directory.join("templates"), b"not a directory").unwrap();
            descriptor
        }),
        ("wrong expected digest", |fixture| {
            let mut descriptor = fixture.standalone_descriptor();
            let wrong_digest = "0".repeat(64);
            assert_ne!(wrong_digest, fixture.template_digest);
            descriptor.adapter_version = format!("arctic-selected-tiny-v2:{wrong_digest}");
            descriptor.package_id = descriptor.derived_package_id().unwrap();
            descriptor.validate_assets().unwrap();
            descriptor
        }),
        ("vocab.txt without [CLS]", |fixture| {
            let descriptor = fixture.standalone_descriptor();
            std::fs::write(fixture.directory.join("vocab.txt"), "[PAD]\n[UNK]\n[SEP]\nage\nhello\n").unwrap();
            descriptor
        }),
    ];
    let mut failures = Vec::new();
    for (name, edit) in rows {
        let row = std::panic::catch_unwind(|| {
            let fixture = ArcticLoadFixture::new();
            let descriptor = edit(&fixture);
            let digest = selected_library_digest(&descriptor.adapter_version).unwrap();
            assert_eq!(
                OnnxArcticSelector::load(fixture.directory.path(), digest).err(),
                Some(RuntimeFailure::AssetMismatch),
                "{name}"
            );
            match load_backend(&descriptor) {
                Err(RuntimeFailure::AssetMismatch) => {}
                Err(other) => panic!("{name}: expected AssetMismatch, got {other:?}"),
                Ok(_) => panic!("{name}: loaded"),
            }
        });
        if row.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn valid_arctic_packages_report_unavailable_backend() {
    if crate::build_serial::test_process::run_in_child() { return; }
    std::env::remove_var("ORT_DYLIB_PATH");

    let rows: [(&str, fn(&ArcticLoadFixture) -> Option<RuntimeFailure>); 3] = [
        ("load_backend", |fixture| load_backend(&fixture.standalone_descriptor()).err()),
        ("standalone_selector", |fixture| standalone_selector(fixture.directory.path(), "owner").err()),
        ("load_member_backend", |fixture| {
            std::fs::remove_file(fixture.directory.join("selector_manifest.json")).unwrap();
            let manifest = serde_json::json!({
                "schema_version": 1,
                "architecture": "arctic-finder-member-v1",
                "head_hidden_size": 1,
                "temperature": 1.0,
                "sequence_lengths": [512],
                "heads": {"categories": {"kind": "multilabel", "labels": ["age", "birthday"]}},
                "inputs": [
                    {"name": "input_high", "dtype": "Float16"},
                    {"name": "input_mid", "dtype": "Float16"},
                    {"name": "input_low", "dtype": "Float16"},
                    {"name": "attention_mask", "dtype": "Float16"}
                ],
                "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"},
                "output": {"name": "logits", "width": 7, "heads": [
                    {"name": "categories", "width": 2, "columns": [0, 2]}
                ]}
            });
            std::fs::write(fixture.directory.join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
            let assets: Vec<_> = std::fs::read_dir(fixture.directory.path()).unwrap().map(|entry| entry.unwrap().path())
                .filter(|path| !path.is_dir()).map(|path| file(&path.file_name().unwrap().to_string_lossy(), &path).unwrap()).collect();
            load_member_backend(&member_descriptor(assets, "model.onnx", "fp16", "onnx-arctic-selector-v1")).err()
        }),
    ];
    let mut failures = Vec::new();
    for (name, load) in rows {
        let row = std::panic::catch_unwind(|| {
            let fixture = ArcticLoadFixture::new();
            let result = load(&fixture);
            assert!(matches!(result, Some(RuntimeFailure::UnavailableBackend)), "{name}: got {result:?}");
        });
        if row.is_err() { failures.push(name); } else { println!("passed row: {name}"); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
#[ignore = "requires real ONNX Arctic members, MOOT_ARCTIC_ONNX_MEMBERS and ORT_DYLIB_PATH"]
fn real_onnx_arctic_members_load_and_classify() {
    let paths = std::env::var_os("MOOT_ARCTIC_ONNX_MEMBERS").filter(|value| !value.is_empty()).expect("member folders");
    for directory in std::env::split_paths(&paths) {
        let assets: Vec<_> = std::fs::read_dir(&directory).unwrap().map(|entry| entry.unwrap().path())
            .filter(|path| !path.is_dir()).map(|path| file(&path.file_name().unwrap().to_string_lossy(), &path).unwrap()).collect();
        let descriptor = member_descriptor(assets, "model.onnx", "fp16", "onnx-arctic-selector-v1");
        let mut backend = load_member_backend(&descriptor).expect("ONNX member loads");
        let label = fact_extraction_kit_providers::ArcticMemberManifest::load(&directory).unwrap().labels()[0].clone();
        let label = RuntimeLabel { id: serde_json::to_string(&("categories", &label)).unwrap(), text: label };
        let request = ClassificationRequest {
            request_id: uuid::Uuid::new_v4(), text: "Alice was born in 1990 in Lyon.".into(), labels: vec![label],
            multi_label: true, task_recipe: "arctic-selected-tiny-v2".into(), limit: 1, deadline_millis: i64::MAX,
        };
        let classification = backend.classify(&request, &std::sync::atomic::AtomicBool::new(false)).expect("classify");
        assert!(matches!(classification.scores.as_slice(), [s] if (0.0..=1.0).contains(&s.value)), "{}", directory.display());
    }
}

/// An installed standalone Arctic selector finding templates through the
/// shared runtime, without the Tiny extractor beside it, so its peak is the
/// selector's. It loads in this process through the test-only in-process
/// manager, so the receipt is the selector's in this process.
/// kgf-model-lab `shared/common/backend_receipts.py` measures the
/// selector's receipt from this run.
#[test]
#[ignore = "requires an installed selector package and MOOT_ARCTIC_SELECTOR_PACKAGE"]
fn installed_selector_finds_templates() {
    let directory = std::path::PathBuf::from(std::env::var_os("MOOT_ARCTIC_SELECTOR_PACKAGE").expect("selector package"));
    let StandaloneSelector { selector, .. } = standalone_selector(&directory, "arctic-live").expect("selector");
    let mut spans = 0;
    for text in ["Alice was born in 1990 in Lyon and moved to Toronto in 2015.",
                 "The patient should not take more than 25 mg before breakfast.",
                 "Our quarterly revenue rose 12 percent on strong cloud sales."] {
        for span in FactSpanListSelector::split(&selector, text, 256).expect("split") {
            selector.find_on(&*crate::process_model_runtime::in_process_manager(), &span.text).expect("find");
            spans += 1;
        }
    }
    assert!(spans >= 3);
    eprintln!("ARCTIC_SELECTOR_LIVE spans={spans}");
    crate::process_model_runtime::hold_for_receipt_sampling();
}
#[test]
fn the_recipe_carries_the_span_rule() {
    // A recipe without the span rule must differ, so completions made without
    // one re-extract.
    assert_eq!(selected_recipe("lib"), "arctic-selected-tiny-v2:arctic-span-split-v2:lib");
    assert_ne!(selected_recipe("lib"), "arctic-selected-tiny-v2:lib");
}
#[test]
fn corrected_prompt_loader_accepts_only_current_recipe() {
    assert_eq!(selected_library_digest("arctic-selected-tiny-v2:unchanged-library").unwrap(), "unchanged-library");
    assert!(selected_library_digest("arctic-selected-tiny-v1:unchanged-library").is_err());
    assert!(selected_library_digest("arctic-selected-tiny-v2:").is_err());
}
