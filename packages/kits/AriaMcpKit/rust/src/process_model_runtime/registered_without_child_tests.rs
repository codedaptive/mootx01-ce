// codechi:test rit
#[allow(unused_imports)]
use model_runtime_kit::{ModelAsset,ModelPackageDescriptor,RuntimeFailure};

/// A descriptor with no assets unless given, for the matchers that read its
/// architecture, backend ABI, task kinds and asset names.
#[allow(dead_code)]
fn bare(architecture:&str,backend_abi:&str,task_kind:&str,assets:Vec<ModelAsset>)->ModelPackageDescriptor {
    ModelPackageDescriptor {
        package_id:format!("{architecture}-bare"),checkpoint_revision:"v".into(),assets,
        tokenizer_hash:String::new(),architecture:architecture.into(),precision:"none".into(),
        backend_abi:backend_abi.into(),adapter_version:"v".into(),
        supported_task_kinds:[task_kind.into()].into(),languages:["en".into()].into(),
        input_limit:1,output_limit:1,installed_bytes:0,estimated_peak_bytes:1,
    }
}

#[test]
fn a_package_a_kits_registration_matches_is_unavailable_without_a_child() {
    #[allow(unused_mut)]
    let mut rows:Vec<(&str,ModelPackageDescriptor,RuntimeFailure)>=Vec::new();
    #[cfg(feature="native-classifier")]
    rows.push(("lattice classifier onnx",bare(lattice_lib_providers::ONNX_LATTICE_CLASSIFIER_ARCHITECTURE,"onnx-gliclass-v1",
        "classification",Vec::new()),RuntimeFailure::UnavailableBackend));
    #[cfg(feature="native-recall-compression")]
    rows.push(("llmlingua mbert",bare("llmlingua2-mbert-onnx","llmlingua-onnx-v1","compression",Vec::new()),
        RuntimeFailure::UnavailableBackend));
    #[cfg(feature="arctic-selector")]
    let fixture=crate::test_scratch::ScratchDir::new("aria-registered-without-child");
    #[cfg(feature="arctic-selector")]
    {
        use fact_extraction_kit_providers::{arctic_selector::ARCTIC_MEMBER_ARCHITECTURE,fact_judge_runtime,
            gliclass_member::MEMBER_MANIFEST,FactJudgePackage};
        use sha2::{Digest,Sha256};
        rows.push(("arctic member",bare(ARCTIC_MEMBER_ARCHITECTURE,"arctic-v1","classification",Vec::new()),
            RuntimeFailure::UnavailableBackend));
        rows.push(("arctic selector",bare("arctic-cls-multihead-v1","arctic-v1","classification",Vec::new()),
            RuntimeFailure::UnavailableBackend));
        rows.push(("gliclass finder member",bare("gliclass-onnx","onnx-gliclass-v1","classification",
            vec![ModelAsset::new(MEMBER_MANIFEST,"/nonexistent/member_manifest.json","0".repeat(64),1)]),
            RuntimeFailure::UnavailableBackend));
        std::fs::create_dir_all(fixture.path()).unwrap();
        let digest=format!("{:x}",Sha256::digest(b"judge-template-registered-without-child"));
        let directory=super::super::native_package_fixtures::judge_package(&fixture.canonical(),"judge",&digest,0.5);
        let package=FactJudgePackage::load(&directory,&digest).unwrap();
        let descriptor=fact_judge_runtime::descriptor(&package).unwrap();
        super::super::JUDGE_BACKENDS.register(package,&descriptor.package_id);
        rows.push(("validated judge",descriptor,RuntimeFailure::UnavailableBackend));
        rows.push(("unregistered judge",bare("stub-judge-v1",fact_judge_runtime::BACKEND_ABI,"classification",Vec::new()),
            RuntimeFailure::UnsupportedPackage));
    }
    let mut failures:Vec<String>=Vec::new();
    for (name,descriptor,expected) in rows {
        match super::super::route_load(&descriptor,None) {
            Err(failure) if failure==expected => {}
            Err(failure) => failures.push(format!("{name}: with no child the load fails {expected:?}; it failed {failure:?}")),
            Ok(_) => failures.push(format!("{name}: with no child the load fails {expected:?}; it loaded in this process")),
        }
    }
    assert!(failures.is_empty(),"{failures:#?}");
}
