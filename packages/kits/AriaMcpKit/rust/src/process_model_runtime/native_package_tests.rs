// codechi:test rit
use super::native_package_fixtures::{write_receipt,write_tiny_package,PEAK};
use super::{native_package_extractor,tiny_extractor,tiny_extractor_selected};
#[cfg(feature="arctic-selector")]
use super::fact_finders_runtime;
use fact_extraction_kit_providers::OnnxTinyPackage;
use fact_extraction_kit_providers::native_fact_package::NativeTinyFactPackage;
use model_runtime_kit::RuntimeFailure;
use serde_json::json;
use crate::test_scratch::ScratchDir;

#[test]
fn tiny_extractor_activates_a_placed_package_and_refuses_one_past_the_budget_or_with_a_foreign_tokenizer() {
    let fixture=ScratchDir::new("aria-tiny-guards");
    let foreign=fixture.join("elsewhere");
    std::fs::create_dir_all(&foreign).unwrap();
    std::fs::write(foreign.join("tokenizer.json"),b"{}").unwrap();
    let rows:[(&str,i64,Option<&std::path::Path>,Result<(),RuntimeFailure>);3]=[
        ("placed",PEAK,None,Ok(())),
        ("over-budget",1_i64<<62,None,Err(RuntimeFailure::ResourceDenied)),
        ("foreign-tokenizer",PEAK,Some(foreign.as_path()),Err(RuntimeFailure::AssetMismatch)),
    ];
    for (name,peak,tokenizer_dir,expected) in rows {
        let package=fixture.join(name);
        write_tiny_package(&package,peak);
        let tokenizer=tokenizer_dir.unwrap_or(&package).join("tokenizer.json");
        let activated=tiny_extractor(&package,&tokenizer,"v",format!("{name}-fixture")).map(|_|());
        assert_eq!(activated,expected,"{name}");
    }
}

#[test]
fn worker_config_refuses_a_receipt_rewritten_after_the_descriptor_was_built() {
    let fixture=ScratchDir::new("aria-tiny-receipt");
    write_tiny_package(fixture.path(),PEAK);
    let descriptor=OnnxTinyPackage::descriptor(fixture.path(),"v").unwrap();
    assert_eq!(OnnxTinyPackage::worker_config(&descriptor).map(|config|config.prefill_tokens),Ok(1024));
    write_receipt(fixture.path(),PEAK+1);
    assert_eq!(OnnxTinyPackage::worker_config(&descriptor).map(|config|config.prefill_tokens),Err(RuntimeFailure::AssetMismatch));
}

/// The estate's quality level rows reach the finder router through the two calls
/// `configured_extraction_cycle` makes (`FactChainPreferences::quality_levels`, then
/// `tiny_extractor_selected`); the table read before them is the GLK table tests'.
#[cfg(feature="arctic-selector")]
#[test]
fn the_quality_level_rows_reach_the_finders_through_the_selected_runtime() {
    let fixture=ScratchDir::new("aria-levels");
    write_tiny_package(fixture.path(),1_073_741_824);
    let tiny=fixture.path().to_path_buf();
    let tokenizer=fixture.join("tokenizer.json");
    let (selector,_)=fact_finders_runtime::leveled_test_package(fixture.path());
    let build=|levels:&[(&str,&str)]| {
        let preferences=crate::runtime::FactChainPreferences{
            levels:levels.iter().map(|(k,v)|(k.to_string(),v.to_string())).collect(),..Default::default()};
        let levels=preferences.quality_levels()?;
        Ok::<_,String>(tiny_extractor_selected(&tiny,&tokenizer,NativeTinyFactPackage::REVISION,"levels-fixture".into(),
            Some(&selector),None,&levels,None,None,None).unwrap().execution_identity().unwrap())
    };
    let plain=build(&[]).unwrap();
    // 95 falls back to the same 90 rule; 80 has its own rule, so it reaches the identity.
    assert_eq!(build(&[("age","95")]).unwrap(),plain);
    assert_ne!(build(&[("age","80")]).unwrap(),plain);
    assert_eq!(build(&[("age","70")]),Err("fact_extraction.level.age must be 95, 90, 85, 80 or 75".to_string()));
}

#[test]
fn native_manifest_dispatch_preserves_tiny_and_rejects_retired_engines_without_loading() {
    let fixture=ScratchDir::new("aria-native-package");
    write_tiny_package(fixture.path(),1_073_741_824);
    let tiny=fixture.path().to_path_buf();
    let tokenizer=fixture.join("tokenizer.json");
    let manifest=fixture.join("package.json");
    let mut value=json!({"version":1,"engine":"tiny","mode":"all",
        "extractorRevision":NativeTinyFactPackage::REVISION,
        "extractorAsset":tiny,"extractorTokenizer":tokenizer});
    let legacy=tiny_extractor(&tiny,&tokenizer,NativeTinyFactPackage::REVISION,
        "legacy-fixture".into()).unwrap();
    for explicit in [true,false] {
        if !explicit {value.as_object_mut().unwrap().remove("engine");}
        std::fs::write(&manifest,serde_json::to_vec(&value).unwrap()).unwrap();
        let extractor=native_package_extractor(&manifest,"tiny-fixture".into()).unwrap();
        assert_eq!(extractor.spec().model_id,legacy.spec().model_id);
        assert_eq!(extractor.spec().model_version,legacy.spec().model_version);
        assert_eq!(extractor.spec().model_id,"numind/NuExtract-1.5-tiny");
    }
    let selector=fixture.join("selector");
    std::fs::create_dir(&selector).unwrap();
    std::fs::write(selector.join("selector_manifest.json"),br#"{"diagnostic_only":true}"#).unwrap();
    // Native parity fixtures cannot accidentally activate in the product.
    assert!(matches!(tiny_extractor_selected(&tiny,&tokenizer,NativeTinyFactPackage::REVISION,
        "diagnostic-fixture".into(),Some(&selector),None,&Default::default(),None,None,None),Err(RuntimeFailure::UnsupportedPackage)));
    for engine in ["nuextract2", "nuextract3"] {
        value["engine"]=json!(engine);
        std::fs::write(&manifest,serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(matches!(native_package_extractor(&manifest,"retired-fixture".into()),
            Err(RuntimeFailure::UnsupportedPackage)));
    }
    value["engine"]=json!("unknown");
    std::fs::write(&manifest,serde_json::to_vec(&value).unwrap()).unwrap();
    assert!(matches!(native_package_extractor(&manifest,"unknown-fixture".into()),
        Err(RuntimeFailure::UnsupportedPackage)));
}
