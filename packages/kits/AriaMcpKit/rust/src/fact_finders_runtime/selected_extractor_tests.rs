// codechi:test rit
//! Tests of `selected_extractor` and the judge stage it attaches: the
//! execution identity, the quality levels, and the Jev judge.
use super::support::{onnx_gliclass_package, tiny_runtime};
use super::{leveled_test_package, load_finder_package, member_descriptors, selected_extractor, test_package, validate_package};
use crate::test_scratch::ScratchDir;
use fact_extraction_kit::{FactExtractor, FactFinderMember, FactRouterThresholdMode};
use fact_extraction_kit_providers::{FactFinderPackage, FactFinderSelector, FactJudgePackage, SelectedTinyFactExtractor};
use model_runtime_kit::{ClassificationRequest, RuntimeFailure};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::Arc};

#[test]
fn the_judge_off_identity_is_the_finders_formula_and_a_judge_extends_it() {
    let root = ScratchDir::new("finders-runtime");
    let (dir, digest) = test_package(root.path());
    let package = FactFinderPackage::load(&dir, None).unwrap();
    let members: Vec<String> = member_descriptors(&package).unwrap().into_iter().map(|(_, d)| d.package_id).collect();
    let runtime = tiny_runtime();
    let base = format!(
        "{}\n{}\n{}\n{}\n{}",
        runtime.execution_identity().unwrap(),
        package.manifest_sha256,
        package.vocab_sha256,
        members.join("\n"),
        digest
    );
    let spec = runtime.spec().clone();
    let plain = selected_extractor(runtime.clone(), spec.clone(), &dir, None, &BTreeMap::new(), None, "fixture".into(), None, None).unwrap();
    // Judge off: exactly the finders' identity formula, so a judge-off
    // estate keeps its recipe and never re-extracts.
    assert_eq!(plain.execution_identity().unwrap(), format!("finders-tiny:{:x}", Sha256::digest(&base)));
    // A threshold-mode setting equal to the package's (bins) changes nothing; one that differs is
    // appended, so switching it re-extracts.
    let same = selected_extractor(runtime.clone(), spec.clone(), &dir, Some(FactRouterThresholdMode::Bins), &BTreeMap::new(), None,
        "fixture".into(), None, None).unwrap();
    assert_eq!(same.execution_identity(), plain.execution_identity());
    let curves = selected_extractor(runtime.clone(), spec.clone(), &dir, Some(FactRouterThresholdMode::Curves), &BTreeMap::new(), None,
        "fixture".into(), None, None).unwrap();
    assert_eq!(curves.execution_identity().unwrap(),
        format!("finders-tiny:{:x}", Sha256::digest(format!("{base}\nthreshold_mode:curves"))));
    assert_eq!(curves.spec(), plain.spec());
    assert_eq!(plain.spec().schema_version, format!("kgf-finders-selected-tiny-v2:arctic-span-split-v2:{digest}"));
    let judge_dir = root.join("judge");
    std::fs::create_dir_all(&judge_dir).unwrap();
    let table = br#"{"default_confidence":0.4,"entries":[]}"#;
    std::fs::write(judge_dir.join("stub_judge_table.json"), table).unwrap();
    let judge_manifest = serde_json::json!({"schema_version": 2, "architecture": "stub-judge-v1",
        "prompt_format": "judge-prompt-v1", "template_sha256": digest,
        "files_sha256": {"stub_judge_table.json": format!("{:x}", Sha256::digest(table))}});
    std::fs::write(judge_dir.join("judge_manifest.json"), serde_json::to_vec(&judge_manifest).unwrap()).unwrap();
    let judge = FactJudgePackage::load(&judge_dir, &digest).unwrap();
    let judge_identity = judge.identity.clone();
    let judged = selected_extractor(runtime, spec, &dir, None, &BTreeMap::new(), Some(judge), "fixture".into(), None, None).unwrap();
    assert_eq!(
        judged.execution_identity().unwrap(),
        format!("finders-tiny:{:x}", Sha256::digest(format!("{base}\n{judge_identity}")))
    );
}
#[test]
fn an_onnx_gliclass_package_validates_and_builds_an_extractor() {
    let root = ScratchDir::new("finders-onnx-extractor");
    let dir = onnx_gliclass_package(root.path());
    assert_eq!(validate_package(&dir), Ok(()));
    let package = load_finder_package(&dir, None).unwrap();
    let descriptors = member_descriptors(&package).unwrap();
    let members: Vec<&str> = descriptors.iter().map(|(_, d)| d.package_id.as_str()).collect();
    let runtime = tiny_runtime();
    let base = format!("{}\n{}\n{}\n{}\n{}", runtime.execution_identity().unwrap(), package.manifest_sha256,
        package.vocab_sha256, members.join("\n"), package.template_sha256);
    let spec = runtime.spec().clone();
    let extractor = selected_extractor(runtime, spec, &dir, None, &BTreeMap::new(), None, "fixture".into(), None, None).unwrap();
    assert_eq!(extractor.execution_identity().unwrap(), format!("finders-tiny:{:x}", Sha256::digest(&base)));
}
#[test]
fn a_candle_only_gliclass_member_folder_is_refused() {
    let root = ScratchDir::new("finders-candle-refused");
    let (dir, _) = test_package(root.path());
    let member = dir.join("factoid_gliclass");
    std::fs::remove_file(member.join("model.onnx")).unwrap();
    for name in ["model.safetensors", "config.json"] {
        std::fs::write(member.join(name), "placeholder").unwrap();
    }
    let manifest_path = member.join("member_manifest.json");
    let mut manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    manifest["runtime"] = "gliclass-candle".into();
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert_eq!(validate_package(&dir).err(), Some("invalid GLiClass finder member".to_string()), "install");
    let runtime = tiny_runtime();
    let spec = runtime.spec().clone();
    assert!(matches!(
        selected_extractor(runtime, spec, &dir, None, &BTreeMap::new(), None, "fixture".into(), None, None),
        Err(RuntimeFailure::UnsupportedPackage)
    ), "load");
}
#[test]
fn the_quality_levels_route_the_finders_and_join_the_identity_only_when_they_change_a_rule() {
    let root = ScratchDir::new("finders-levels");
    let (dir, _) = leveled_test_package(root.path());
    let runtime = tiny_runtime();
    let spec = runtime.spec().clone();
    let build = |levels: &[(&str, u8)]| {
        let levels: BTreeMap<String, u8> = levels.iter().map(|(k, l)| (k.to_string(), *l)).collect();
        selected_extractor(runtime.clone(), spec.clone(), &dir, None, &levels, None, "fixture".into(), None, None)
            .unwrap()
            .execution_identity()
            .unwrap()
    };
    let package = FactFinderPackage::load(&dir, None).unwrap();
    let members: Vec<String> = member_descriptors(&package).unwrap().into_iter().map(|(_, d)| d.package_id).collect();
    let base = format!("{}\n{}\n{}\n{}\n{}", runtime.execution_identity().unwrap(), package.manifest_sha256,
        package.vocab_sha256, members.join("\n"), package.template_sha256);
    let identity = |suffix: &str| format!("finders-tiny:{:x}", Sha256::digest(format!("{base}{suffix}")));
    // The default levels, and 95 falling back to the same 90 rule: the plain identity.
    assert_eq!(build(&[]), identity(""));
    assert_eq!(build(&[("age", 95)]), identity(""));
    // 80 has its own rule; 75 has none at or looser, the bins cut: each names what moved.
    assert_eq!(build(&[("age", 80)]), identity("\nquality_levels:age=80"));
    assert_eq!(build(&[("age", 75)]), identity("\nquality_levels:age=bins"));
    assert_eq!(package.with_quality_levels(&BTreeMap::from([("age".to_string(), 95)])).unwrap().quality_level_report(),
        "fallback age 95 -> 90, event 90 -> bins cut");
}

/// Answers every Jev request offline, counting them.
struct OfflineJev(std::sync::atomic::AtomicUsize);
impl fact_extraction_kit_providers::JevTransport for OfflineJev {
    fn post(&self, _: &[u8], _: &str) -> Result<fact_extraction_kit_providers::jev_fact_judge::JevHttpResponse,
        fact_extraction_kit_providers::jev_fact_judge::JevJudgeFailure> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Err(fact_extraction_kit_providers::jev_fact_judge::JevJudgeFailure::Offline)
    }
}
/// `judged` makes the Jev setup the judge stage: none without it; with it,
/// a candidate from a source that may not leave sends nothing, one that may
/// sends one request, and the offline answer leaves it unjudged (no local
/// judge here).
#[test]
fn judged_makes_the_jev_setup_the_judge_stage() {
    use fact_extraction_kit::{FactJudgeCandidate, FactJudgment, FactSourceAccess};
    let root = ScratchDir::new("finders-jev");
    let (dir, _) = test_package(root.path());
    let extractor = || {
        let package = FactFinderPackage::load(&dir, None).unwrap();
        let library = package.library.clone();
        let selector = FactFinderSelector::new(package,
            Arc::new(|_: &str, _: FactFinderMember, _: &ClassificationRequest| Err(RuntimeFailure::UnsupportedPackage))).unwrap();
        let runtime = tiny_runtime();
        let spec = runtime.spec().clone();
        SelectedTinyFactExtractor::new(spec, None, library, Arc::new(selector),
            Arc::new(move |prompt, budget| runtime.generate_prompt(prompt, budget)))
    };
    assert!(super::super::arctic_selector_runtime::judged(extractor(), None, "fixture", None).unwrap().judge().is_none());
    let transport = Arc::new(OfflineJev(std::sync::atomic::AtomicUsize::new(0)));
    let setup = fact_extraction_kit_providers::JevJudgeSetup {
        key_source: fact_extraction_kit_providers::jev_fixed_key(
            fact_extraction_kit_providers::JevKey::new("fixture-jev-key-NOT-REAL-7f3a9c").unwrap()),
        clock: Arc::new(|| 0),
        transport: transport.clone(),
        failure_log: None,
    };
    let judge = super::super::arctic_selector_runtime::judged(extractor(), None, "fixture", Some(setup)).unwrap()
        .judge().expect("the Jev judge is the judge stage");
    let candidate = FactJudgeCandidate { template: "age".into(), variant: None,
        fields: [("subject".to_string(), "Maya".to_string()), ("value".to_string(), "34".to_string())].into() };
    assert_eq!(judge.judge(&candidate, "Maya is 34.", &FactSourceAccess::LOCAL_ONLY).unwrap(), FactJudgment::Unjudged);
    assert_eq!(transport.0.load(std::sync::atomic::Ordering::SeqCst), 0);
    let permitted = FactSourceAccess { sensitivity: 0, exportability: 32, provenance_sensitivity: 0, vault_class: false };
    assert_eq!(judge.judge(&candidate, "Maya is 34.", &permitted).unwrap(), FactJudgment::Unjudged);
    assert_eq!(transport.0.load(std::sync::atomic::Ordering::SeqCst), 1);
}
