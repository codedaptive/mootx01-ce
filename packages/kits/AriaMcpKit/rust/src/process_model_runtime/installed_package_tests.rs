// codechi:test zut
//! Activation against an installed package's record (`model-package.json`):
//! each file is checked against its pinned size and sha256 before any
//! descriptor is built, and the validation `mootx01 models install` runs is the
//! activation's own.

use std::path::{Path,PathBuf};
use model_runtime_kit::{InstalledModelPackage,PinnedFile,RuntimeFailure};
use super::{installed_package_keys,tiny_extractor_selected,validate_installed_package,verify_installed_record};
use crate::sha256_hex::sha256_hex;
use super::native_package_fixtures::{write_tiny_package,PEAK};
#[cfg(feature="arctic-selector")]
use super::fact_finders_runtime;
#[cfg(feature="arctic-selector")]
use super::native_package_fixtures::judge_package;
use crate::test_scratch::ScratchDir;

const WEIGHTS_ID:&str="tiny-entry/q4-s42/best@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac";
const OTHER:&str="other-entry/q4-s42/best@0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// One scratch root per installed package, created here. The package reads
/// report the paths they are given, so the tests use `canonical()`.
fn fixture(name:&str)->ScratchDir {
    let scratch=ScratchDir::new(&format!("installed-{name}"));
    std::fs::create_dir_all(scratch.path()).unwrap();
    scratch
}

/// Write the install record for every regular file under `directory`
/// (an earlier record is not one of them).
fn write_record(directory:&Path,kind:&str) {
    let _=std::fs::remove_file(directory.join(model_runtime_kit::INSTALLED_PACKAGE_FILE));
    let files=model_runtime_kit::regular_files_under(directory).unwrap().into_iter().map(|path| {
        let bytes=std::fs::read(directory.join(&path)).unwrap();
        PinnedFile {path,sha256:sha256_hex(&bytes),bytes:bytes.len() as i64}
    }).collect();
    let record=InstalledModelPackage::new("p",kind,"candle",&"a".repeat(64),WEIGHTS_ID,files).unwrap();
    std::fs::write(directory.join(model_runtime_kit::INSTALLED_PACKAGE_FILE),record.to_bytes()).unwrap();
}

fn tiny_package(root:&Path)->(PathBuf,PathBuf) {
    let dir=root.join("tiny");
    write_tiny_package(&dir,PEAK);
    std::fs::write(dir.join(model_runtime_kit::export_receipt::FILE_NAME),format!(
        r#"{{"schema_version":1,"weights_id":"{WEIGHTS_ID}","prefill_tokens":1024,"measured_peak_bytes":4007839856}}"#)).unwrap();
    write_record(&dir,"extractor");
    (dir.clone(),dir.join("tokenizer.json"))
}

#[test]
fn a_tampered_and_an_oversized_pinned_file_are_each_refused_before_any_load() {
    let fixture=fixture("tamper");
    let root=fixture.canonical();
    let (dir,tokenizer)=tiny_package(&root);
    let select=||tiny_extractor_selected(&dir,&tokenizer,"v","owner".into(),None,None,&Default::default(),None,None,None);
    select().expect("the placed package activates");
    let graph=dir.join("prefill_b.onnx");
    let pinned=std::fs::read(&graph).unwrap();
    let mut tampered=pinned.clone(); *tampered.last_mut().unwrap()^=1;
    std::fs::write(&graph,&tampered).unwrap();
    assert_eq!(verify_installed_record(&dir).unwrap_err(),"prefill_b.onnx does not match its pinned sha256");
    assert!(matches!(select(),Err(RuntimeFailure::AssetMismatch)));
    let mut oversized=pinned.clone(); oversized.extend_from_slice(&[0;32]);
    std::fs::write(&graph,&oversized).unwrap();
    assert_eq!(verify_installed_record(&dir).unwrap_err(),format!("prefill_b.onnx is {} bytes; the manifest pins {}",oversized.len(),pinned.len()));
    assert!(matches!(select(),Err(RuntimeFailure::AssetMismatch)));
}

#[test]
fn an_extractor_package_validates_to_its_receipts_weights_id_or_is_refused() {
    let fixture=fixture("weights");
    let root=fixture.canonical();
    let cases:Vec<(&str,fn(&Path),Result<Option<String>,String>)>=vec![
        ("placed",|_|{},Ok(Some(WEIGHTS_ID.to_string()))),
        ("receipt without prefill or peak stating another weights_id",|dir|std::fs::write(dir.join(model_runtime_kit::export_receipt::FILE_NAME),
            format!(r#"{{"schema_version":1,"weights_id":"{OTHER}"}}"#)).unwrap(),
            Ok(Some(OTHER.to_string()))),
        ("schema 2 receipt",|dir|std::fs::write(dir.join(model_runtime_kit::export_receipt::FILE_NAME),
            format!(r#"{{"schema_version":2,"weights_id":"{WEIGHTS_ID}","prefill_tokens":1024,"measured_peak_bytes":7}}"#)).unwrap(),
            Ok(None)),
        ("no receipt",|dir|std::fs::remove_file(dir.join(model_runtime_kit::export_receipt::FILE_NAME)).unwrap(),
            Ok(None)),
        ("oversized receipt",|dir|std::fs::write(dir.join(model_runtime_kit::export_receipt::FILE_NAME),vec![b' ';64*1024+1]).unwrap(),
            Err("the export receipt is refused: NuExtract receipt tampered: export receipt is not a regular file within the size bound".to_string())),
        ("no decode graph",|dir|std::fs::remove_file(dir.join("decode_b.onnx")).unwrap(),
            Err("the extractor package is refused (assetMismatch)".to_string())),
    ];
    for (name,change,expected) in cases {
        let (dir,_)=tiny_package(&root.join(name));
        change(&dir);
        write_record(&dir,"extractor");
        assert_eq!(validate_installed_package("extractor",&dir,None),expected,"{name}");
    }
    let (dir,_)=tiny_package(&root);
    assert_eq!(installed_package_keys("extractor",&dir).unwrap(),vec![
        ("onnx_asset".to_string(),dir.display().to_string()),("tokenizer".to_string(),dir.join("tokenizer.json").display().to_string())]);
}

#[cfg(feature="arctic-selector")]
#[test]
fn install_validation_is_the_activations_a_finder_and_a_judge_validate_and_no_record_does_not() {
    let fixture=fixture("finders");
    let root=fixture.canonical();
    let (finders,digest)=fact_finders_runtime::test_package(&root);
    assert_eq!(validate_installed_package("finder",&finders,None).unwrap_err(),
        "installed model package has no install record");
    write_record(&finders,"finder");
    assert_eq!(validate_installed_package("finder",&finders,None).unwrap(),None);
    let judge=judge_package(&root,"judge",&digest,0.4);
    write_record(&judge,"judge");
    assert_eq!(validate_installed_package("judge",&judge,Some(&finders)).unwrap(),None);
    assert_eq!(validate_installed_package("judge",&judge,None).unwrap_err(),
        "a judge package needs the finder package installed first");
}

#[test]
fn install_validation_refuses_a_judge_and_an_extractor_over_the_process_budget() {
    let fixture=fixture("over-budget");
    let root=fixture.canonical();
    let huge:i64=1<<62;
    #[cfg(feature="arctic-selector")]
    {
        let (finders,digest)=fact_finders_runtime::test_package(&root);
        let judge=super::native_package_test_support::cross_encoder_judge_package(&root,"judge",&digest,"onnx",Some(huge));
        write_record(&judge,"judge");
        assert_eq!(validate_installed_package("judge",&judge,Some(&finders)).unwrap_err(),
            "the judge package is refused (resourceDenied)");
    }
    let (dir,_)=tiny_package(&root);
    std::fs::write(dir.join(model_runtime_kit::export_receipt::FILE_NAME),format!(
        r#"{{"schema_version":1,"weights_id":"{WEIGHTS_ID}","prefill_tokens":1024,"measured_peak_bytes":{huge}}}"#)).unwrap();
    write_record(&dir,"extractor");
    assert_eq!(validate_installed_package("extractor",&dir,None).unwrap_err(),
        "the extractor package is refused (resourceDenied)");
}

#[test]
fn a_base_package_returns_its_checkpoint_digest_and_no_keys() {
    let fixture = fixture("base");
    let dir = fixture.canonical();
    let digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let inputs = serde_json::json!([{"name":"layers.0.q_proj.a","layer":0,"projection":"q_proj",
        "role":"A","shape":[2,2],"dtype":"float16"}]);
    for (checkpoint, adapter_inputs, expected) in [
        (digest, inputs.clone(), Ok(Some(digest.to_string()))),
        (digest, serde_json::json!([]), Err("the base package is refused: base manifest is malformed: adapter_inputs is not a non-empty array".into())),
        ("abc", inputs, Err("the base package is refused: base manifest is malformed: checkpoint_sha256 is not 64 lowercase hex characters".into())),
    ] {
        let manifest = serde_json::json!({"checkpoint_sha256":checkpoint,"adapter_inputs":adapter_inputs});
        std::fs::write(dir.join("base-manifest.json"), manifest.to_string()).unwrap();
        write_record(&dir, "base");
        assert_eq!(validate_installed_package("base", &dir, None), expected, "{manifest}");
    }
    assert_eq!(installed_package_keys("base", &dir), Ok(vec![]));
}

#[test]
fn an_adapter_package_validates_its_tensors_without_a_base_and_returns_no_keys() {
    let fixture = fixture("adapter");
    let dir = fixture.canonical();
    let tensor = "layers.0.q_proj.a";
    for (form, name, end, expected) in [
        ("runtime-lora-v1", tensor, 8, Ok(Some("2711c495332fbd9ab5890d520e59d5348668b5ed622cabb88a9ad9447479bde4".into()))),
        ("runtime-lora-v0", tensor, 8, Err("the adapter package is refused: adapter qa manifest is malformed: form runtime-lora-v0 is not runtime-lora-v1".into())),
        ("runtime-lora-v1", "missing", 8, Err(r#"the adapter package is refused: adapter qa tensor names differ: missing ["missing"], unexpected ["layers.0.q_proj.a"]"#.into())),
        ("runtime-lora-v1", tensor, 6, Err("the adapter package is refused: adapter qa tensor layers.0.q_proj.a byte size does not match its shape".into())),
    ] {
        let manifest = serde_json::json!({
            "adapter_id":"qa", "form":form, "rank":2, "alpha":2, "projections":["q_proj"], "templates":[],
            "base_checkpoint_sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "tensors":[{"name":name,"shape":[2,2],"dtype":"float16"}]
        });
        std::fs::write(dir.join("adapter-manifest.json"), manifest.to_string()).unwrap();
        let header = format!(r#"{{"layers.0.q_proj.a":{{"dtype":"F16","shape":[2,2],"data_offsets":[0,{end}]}}}}"#);
        let mut bytes = u64::try_from(header.len()).unwrap().to_le_bytes().to_vec();
        bytes.extend_from_slice(header.as_bytes());
        bytes.extend_from_slice(&[0; 8]);
        std::fs::write(dir.join("adapter.safetensors"), bytes).unwrap();
        write_record(&dir, "adapter");
        assert_eq!(validate_installed_package("adapter", &dir, None), expected, "{form} {name} {end}");
    }
    assert_eq!(installed_package_keys("adapter", &dir), Ok(vec![]));
}

#[test]
fn a_lattice_classifier_package_is_keyed_and_validated_by_its_model_onnx() {
    let fixture=fixture("lattice");
    let root=fixture.canonical();
    let weights="FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5.weights";
    let placed=root.join("placed");
    std::fs::create_dir_all(&placed).unwrap();
    std::fs::write(placed.join("model.onnx"),b"graph").unwrap();
    std::fs::write(placed.join(weights),b"weights").unwrap();
    write_record(&placed,"lattice-classifier");
    assert_eq!(installed_package_keys("lattice-classifier",&placed).unwrap(),
        vec![("classifier_onnx_asset".to_string(),placed.join("model.onnx").display().to_string())]);
    let no_graph=root.join("no-graph");
    std::fs::create_dir_all(&no_graph).unwrap();
    std::fs::write(no_graph.join(weights),b"weights").unwrap();
    write_record(&no_graph,"lattice-classifier");
    let cases:[(&Path,Result<Option<String>,String>);2]=[
        (&placed,Ok(None)),
        (&no_graph,Err("the lattice-classifier package has no model.onnx".to_string())),
    ];
    for (dir,expected) in cases {
        assert_eq!(validate_installed_package("lattice-classifier",dir,None),expected,"{}",dir.display());
    }
}

#[cfg(feature="arctic-selector")]
#[test]
fn judge_descriptor_returns_the_descriptor_and_the_template_library_digest_or_the_refusal() {
    let fixture=fixture("judge-descriptor");
    let root=fixture.canonical();
    let (finders,digest)=fact_finders_runtime::test_package(&root);
    let matching=judge_package(&root,"judge",&digest,0.4);
    let other_digest="0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    assert_ne!(other_digest,digest);
    let mismatched=judge_package(&root,"mismatched",other_digest,0.4);
    let no_selector=root.join("no-selector");
    std::fs::create_dir_all(&no_selector).unwrap();
    let cases:[(&str,&Path,Option<&Path>,Result<(Vec<&str>,String),String>);4]=[
        ("matching judge",&matching,Some(&finders),Ok((vec!["judge/judge_manifest.json","judge/stub_judge_table.json"],digest.clone()))),
        ("selector without manifest",&matching,Some(&no_selector),
            Err("the finder package's template library is refused: selector manifest is unreadable".to_string())),
        ("template digest differs",&mismatched,Some(&finders),
            Err("judge template_sha256 differs from the selector library digest".to_string())),
        ("judge without manifest",&no_selector,Some(&finders),
            Err("judge manifest is unreadable".to_string())),
    ];
    for (name,judge,selector,expected) in cases {
        let actual=super::judge_descriptor(judge,selector);
        assert_eq!(actual.as_ref().map(|(descriptor,library_digest)|
            (descriptor.assets.iter().map(|asset|asset.name.as_str()).collect::<Vec<_>>(),library_digest.clone())).map_err(Clone::clone),expected,"{name}");
    }
}
