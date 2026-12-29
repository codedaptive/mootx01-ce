// codechi:test rit
use std::path::Path;
use std::sync::Arc;
use super::native_package_fixtures::{judge_package,write_tiny_package};
use super::native_package_test_support::cross_encoder_judge_package;
use super::{arctic_selector_runtime,fact_finders_runtime,require_fits_budget,tiny_extractor_selected};
use fact_extraction_kit_providers::native_fact_package::NativeTinyFactPackage;
use model_runtime_kit::RuntimeFailure;
use crate::test_scratch::ScratchDir;

#[cfg(feature="arctic-selector")]
#[test]
fn a_stub_judge_package_activates_through_the_selected_runtime_and_joins_the_identity() {
    let fixture=ScratchDir::new("aria-judge");
    write_tiny_package(fixture.path(),1_073_741_824);
    let tiny=fixture.path().to_path_buf();
    let tokenizer=fixture.join("tokenizer.json");
    let (selector,digest)=fact_finders_runtime::test_package(fixture.path());
    let judge=judge_package(fixture.path(),"judge",&digest,0.5);
    let other=judge_package(fixture.path(),"other",&digest,0.7);
    let build=|judge:Option<&Path>| tiny_extractor_selected(&tiny,&tokenizer,
        NativeTinyFactPackage::REVISION,"judge-fixture".into(),Some(&selector),None,&Default::default(),judge,None,None);
    let plain=build(None).unwrap().execution_identity().unwrap();
    let judged=build(Some(&judge)).unwrap().execution_identity().unwrap();
    // No judge: the identity is the selector's alone, byte for byte, so a
    // judge-off estate never re-extracts.
    assert_eq!(build(None).unwrap().execution_identity().unwrap(),plain);
    assert!(plain.starts_with("finders-tiny:"));
    assert_ne!(judged,plain);
    assert_ne!(build(Some(&other)).unwrap().execution_identity().unwrap(),judged);
    // An invalid judge, or a judge without a selector, leaves extraction off.
    let mismatched=judge_package(fixture.path(),"mismatched","another-library",0.5);
    assert!(matches!(build(Some(&mismatched)),Err(RuntimeFailure::UnsupportedPackage)));
    assert!(matches!(tiny_extractor_selected(&tiny,&tokenizer,NativeTinyFactPackage::REVISION,
        "judge-fixture".into(),None,None,&Default::default(),Some(&judge),None,None),Err(RuntimeFailure::UnsupportedPackage)));
    assert_eq!(arctic_selector_runtime::identity_input("base".into(),None),"base");
    // Through the settings as the product reads them (`fact_chain_settings`): the judge package
    // installed and no switch builds the judge-less extractor, so nothing it files carries a
    // judge score; `judge: on` builds the judged one.
    // The switch is an estate preferences row; the package paths stay in config.json.
    let from_settings=|mut fact:serde_json::Value| {
        let switch=fact.as_object_mut().unwrap().remove("judge").map(|v|v.as_str().unwrap().to_string());
        let preferences=crate::runtime::FactChainPreferences{rows:switch.map(|v|(genius_locus_kit::estate_preference_table::EstatePreferenceRow::FactJudge,v)).into_iter().collect(),..Default::default()};
        let chain=crate::runtime::fact_chain_settings(Some(&serde_json::json!({"fact_extraction":fact})),&preferences).unwrap();
        let extractor=tiny_extractor_selected(&tiny,&tokenizer,NativeTinyFactPackage::REVISION,"judge-fixture".into(),
            chain.selector_package.as_deref(),chain.threshold_mode,&Default::default(),chain.judge_package.as_deref(),None,None).unwrap();
        (extractor.execution_identity().unwrap(),extractor.default_confidence_floor())
    };
    assert_eq!(from_settings(serde_json::json!({"selector_package":selector,"judge_package":judge})),(plain.clone(),None));
    assert_eq!(from_settings(serde_json::json!({"selector_package":selector,"judge_package":judge,"judge":"off"})),(plain.clone(),None));
    assert_eq!(from_settings(serde_json::json!({"selector_package":selector,"judge_package":judge,"judge":"on"})),(judged.clone(),None));
    // A package that declares `default_switch: on` and `default_cut: 0.2` (the chosen judge): with no
    // setting it runs, and its cut is the floor while the estate sets none; the setting off still wins.
    let chosen=judge_package(fixture.path(),"chosen",&digest,0.5);
    let manifest_path=chosen.join("judge_manifest.json");
    let mut manifest:serde_json::Value=serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    manifest["default_switch"]="on".into();
    manifest["default_cut"]=0.2.into();
    std::fs::write(&manifest_path,serde_json::to_vec(&manifest).unwrap()).unwrap();
    let chosen_identity=build(Some(&chosen)).unwrap().execution_identity().unwrap();
    assert_ne!(chosen_identity,plain);
    assert_eq!(from_settings(serde_json::json!({"selector_package":selector,"judge_package":chosen})),(chosen_identity,Some(0.2)));
    assert_eq!(from_settings(serde_json::json!({"selector_package":selector,"judge_package":chosen,"judge":"off"})),(plain,None));
}

/// Records every Jev request; building never sends one.
struct CountingJevTransport(std::sync::atomic::AtomicUsize);
impl fact_extraction_kit_providers::JevTransport for CountingJevTransport {
    fn post(&self,_:&[u8],_:&str)->Result<fact_extraction_kit_providers::jev_fact_judge::JevHttpResponse,
        fact_extraction_kit_providers::jev_fact_judge::JevJudgeFailure> {
        self.0.fetch_add(1,std::sync::atomic::Ordering::SeqCst);
        Err(fact_extraction_kit_providers::jev_fact_judge::JevJudgeFailure::Offline)
    }
}

/// The Jev judge through the estate's rows as the product reads them
/// (`jev_judge_setup`): off by default, the judge stage only when the
/// switch is on and a key is set, never in the identity, and a switch row
/// that names nothing leaves it off.
#[cfg(feature="arctic-selector")]
#[test]
fn the_jev_switch_gates_the_cloud_judge_and_never_joins_the_identity() {
    use genius_locus_kit::estate_preference_table::EstatePreferenceRow as Row;
    let fixture=ScratchDir::new("aria-jev");
    write_tiny_package(fixture.path(),1_073_741_824);
    let tiny=fixture.path().to_path_buf();
    let tokenizer=fixture.join("tokenizer.json");
    let (selector,digest)=fact_finders_runtime::test_package(fixture.path());
    let judge=judge_package(fixture.path(),"judge",&digest,0.5);
    // A canned stand-in for a TypeSafe key.
    const CANNED_KEY:&str="fixture-jev-key-NOT-REAL-7f3a9c";
    let transport=Arc::new(CountingJevTransport(std::sync::atomic::AtomicUsize::new(0)));
    // The live table the setup reads; the snapshot rows decide whether to wrap.
    let registry=crate::estate_registry::EstateRegistry::new_inmemory();
    let table=registry.coord.lock().unwrap().preference_table(&registry.default.handle).unwrap();
    let setup=|rows:&[(Row,&str)]| crate::runtime::jev_judge_setup(&crate::runtime::FactChainPreferences::with(rows),
        Some(table.clone())).map(|mut setup| { setup.transport=transport.clone(); setup });
    let build=|judge:Option<&Path>,rows:&[(Row,&str)]| tiny_extractor_selected(&tiny,&tokenizer,
        NativeTinyFactPackage::REVISION,"jev-fixture".into(),Some(&selector),None,&Default::default(),judge,None,setup(rows)).unwrap();
    let plain=build(None,&[]).execution_identity();
    for rows in [&[(Row::JevJudgeKey,CANNED_KEY)][..],&[(Row::JevJudgeKey,CANNED_KEY),(Row::JevJudgeSwitch,"off")],
                 &[(Row::JevJudgeSwitch,"on")],&[(Row::JevJudgeKey,CANNED_KEY),(Row::JevJudgeSwitch,"maybe")]] {
        assert!(setup(rows).is_none(),"{rows:?}");
        assert_eq!(build(None,rows).execution_identity(),plain);
    }
    // On with a key: a setup (its Debug shows no key), and the identity is unchanged. That the
    // setup becomes the judge stage is `judged`'s test in fact_finders_runtime/selected_extractor_tests.rs.
    let on=[(Row::JevJudgeKey,CANNED_KEY),(Row::JevJudgeSwitch,"on")];
    assert!(format!("{:?}",setup(&on).unwrap()).find(CANNED_KEY).is_none());
    // No live table: no Jev judge, so no key is held that turning the switch off could not stop.
    assert!(crate::runtime::jev_judge_setup(&crate::runtime::FactChainPreferences::with(&on),None).is_none());
    assert_eq!(build(None,&on).execution_identity(),plain);
    // With the local judge too, the identity is the local judge's.
    assert_eq!(build(Some(&judge),&on).execution_identity(),build(Some(&judge),&[]).execution_identity());
    assert_eq!(transport.0.load(std::sync::atomic::Ordering::SeqCst),0);
}

#[cfg(feature="arctic-selector")]
#[test]
fn a_model_judge_package_for_another_runtime_or_over_budget_leaves_extraction_off_and_one_without_or_with_a_short_receipt_is_charged_its_installed_bytes() {
    let fixture=ScratchDir::new("aria-model-judge");
    write_tiny_package(fixture.path(),1_073_741_824);
    let tiny=fixture.path().to_path_buf();
    let tokenizer=fixture.join("tokenizer.json");
    let (selector,digest)=fact_finders_runtime::test_package(fixture.path());
    let build=|judge:&Path| tiny_extractor_selected(&tiny,&tokenizer,
        NativeTinyFactPackage::REVISION,"judge-fixture".into(),Some(&selector),None,&Default::default(),Some(judge),None,None);
    for runtime in ["coreai","candle"] {
        let dir=cross_encoder_judge_package(fixture.path(),runtime,&digest,runtime,Some(2_054_833_904));
        assert!(matches!(build(&dir),Err(RuntimeFailure::UnsupportedPackage)),"{runtime}");
        let reason=fact_extraction_kit_providers::FactJudgePackage::load(&dir,&digest).err().unwrap().to_string();
        assert!(reason.ends_with(&format!("judge package is for the {runtime} runtime; this port runs onnx")),"{reason}");
    }
    let unmeasured=cross_encoder_judge_package(fixture.path(),"unmeasured",&digest,"onnx",None);
    assert!(build(&unmeasured).is_ok());
    let package=fact_extraction_kit_providers::FactJudgePackage::load(&unmeasured,&digest).unwrap();
    let charged=fact_extraction_kit_providers::fact_judge_runtime::descriptor(&package).unwrap();
    assert_eq!(charged.estimated_peak_bytes,charged.installed_bytes);
    let onnx=cross_encoder_judge_package(fixture.path(),"onnx",&digest,"onnx",Some(2_054_833_904));
    assert!(build(&onnx).is_ok());
    let package=fact_extraction_kit_providers::FactJudgePackage::load(&onnx,&digest).unwrap();
    assert_eq!(fact_extraction_kit_providers::fact_judge_runtime::descriptor(&package).unwrap().estimated_peak_bytes,2_054_833_904);
    let candidate=fact_extraction_kit::FactJudgeCandidate{template:"t".into(),variant:None,fields:Default::default()};
    let judge=|| package.judge.judge(&candidate,"span",&fact_extraction_kit::FactSourceAccess::LOCAL_ONLY).unwrap_err().to_string();
    let model_bytes=std::fs::read(onnx.join("model.onnx")).unwrap();
    std::fs::write(onnx.join("model.onnx"),b"onnX").unwrap();
    assert_eq!(judge(),"invalid request: judge package files changed before the model loaded");
    std::fs::write(onnx.join("model.onnx"),&model_bytes).unwrap();
    assert_eq!(judge(),"invalid request: judge package files changed before the model loaded");
    let short=cross_encoder_judge_package(fixture.path(),"short",&digest,"onnx",Some(1));
    assert!(build(&short).is_ok());
    let package=fact_extraction_kit_providers::FactJudgePackage::load(&short,&digest).unwrap();
    let charged=fact_extraction_kit_providers::fact_judge_runtime::descriptor(&package).unwrap();
    assert_eq!(charged.estimated_peak_bytes,charged.installed_bytes);
    let huge=cross_encoder_judge_package(fixture.path(),"huge",&digest,"onnx",Some(1_i64<<62));
    assert!(matches!(build(&huge),Err(RuntimeFailure::UnsupportedPackage)));
    let package=fact_extraction_kit_providers::FactJudgePackage::load(&huge,&digest).unwrap();
    let refused=fact_extraction_kit_providers::fact_judge_runtime::descriptor(&package).and_then(|d|require_fits_budget(&d));
    assert_eq!(refused.err(),Some(RuntimeFailure::ResourceDenied));
}
