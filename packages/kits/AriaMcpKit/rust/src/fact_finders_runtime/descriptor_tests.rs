// codechi:test rit
use fact_extraction_kit_providers::test_support::model_naming_weights;
use super::support::{onnx_gliclass_package, WORD_PIECE_JSON};
use super::{
    descriptor, gliclass_member_files, load_finder_package, member_descriptors, test_package, validate_package, MEMBER_PEAK_BYTES,
};
use crate::test_scratch::ScratchDir;
use fact_extraction_kit_providers::{onnx_arctic_member_files, FactFinderPackage};
use model_runtime_kit::RuntimeFailure;
use sha2::Digest;
use std::path::Path;

fn arctic_descriptor(dir: &Path) -> Result<model_runtime_kit::ModelPackageDescriptor, RuntimeFailure> {
    let package = FactFinderPackage::load(dir, None).unwrap();
    let mut descriptors = member_descriptors(&package)?;
    assert_eq!(descriptors[0].0, "fact_arctic");
    Ok(descriptors.remove(0).1)
}

#[test]
fn each_member_descriptor_lists_its_files_and_the_gliclass_one_carries_the_member_shape() {
    let root = ScratchDir::new("finders-descriptor");
    let (dir, _) = test_package(root.path());
    let package = FactFinderPackage::load(&dir, None).unwrap();
    let descriptors = member_descriptors(&package).unwrap();
    let keys: Vec<&str> = descriptors.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(keys, ["fact_arctic", "factoid_gliclass"]);
    let gliclass = &descriptors[1].1;
    assert_eq!(gliclass.architecture, "gliclass-onnx");
    assert_eq!(gliclass.package_id, "ad79bad667c01c85db3cc68fab55629a485c4e277c0e6eb7012896ddc6a75b6a");
    let names: Vec<&str> = gliclass.assets.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["export-receipt.json", "member_manifest.json", "model.onnx", "tokenizer.json"]);
    assert_eq!(gliclass.estimated_peak_bytes, MEMBER_PEAK_BYTES);
    let shape = fact_extraction_kit_providers::gliclass_runtime::GliclassRuntimeShape::for_package(gliclass, "gliclass-onnx").unwrap();
    assert_eq!((shape.label_capacity, shape.sequence_length, shape.temperature, shape.class_token_pooling), (1, 1088, 1.44, fact_extraction_kit_providers::gliclass_runtime::ClassTokenPooling::Average));
    let arctic = &descriptors[0].1;
    assert_eq!(arctic.architecture, "arctic-finder-member-v1");
    assert_eq!(arctic.backend_abi, "onnx-arctic-selector-v1");
    assert_eq!(arctic.precision, "fp16");
    std::fs::write(dir.join("fact_arctic/model.onnx"), "changed").unwrap();
    assert!(arctic.validate_assets().is_err());
}

#[test]
fn member_descriptors_is_reached_through_process_model_runtime() {
    let root = ScratchDir::new("finders-descriptor-public-path");
    let (dir, _) = test_package(root.path());
    let package = FactFinderPackage::load(&dir, None).unwrap();
    let descriptors = crate::process_model_runtime::member_descriptors(&package).unwrap();
    let keys: Vec<&str> = descriptors.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(keys, ["fact_arctic", "factoid_gliclass"]);
}

#[test]
fn gliclass_member_descriptor_refuses_invalid_pooling_manifests() {
    let root = ScratchDir::new("finders-pooling");
    let (dir, _) = test_package(root.path());
    let member = dir.join("factoid_gliclass");
    let manifest_path = member.join("member_manifest.json");
    let original: serde_json::Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    let files = gliclass_member_files(&member, "gliclass-onnx").unwrap();
    let cases: [(&str, i64, Option<&str>); 3] = [
        ("schema 1 with first pooling", 1, Some("first")),
        ("schema 2 without class_token_pooling", 2, None),
        ("schema 2 with max pooling", 2, Some("max")),
    ];
    for (label, schema_version, pooling) in cases {
        let mut manifest = original.clone();
        manifest["schema_version"] = schema_version.into();
        match pooling {
            Some(mode) => manifest["class_token_pooling"] = mode.into(),
            None => {
                manifest.as_object_mut().unwrap().remove("class_token_pooling");
            }
        }
        std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        let d = descriptor(&member, &files)
            .unwrap_or_else(|error| panic!("{label}: descriptor refused: {error:?}"));
        assert!(d.validate_assets().is_ok(), "{label}: assets hash as written");
        assert_eq!(
            fact_extraction_kit_providers::gliclass_member::GliclassMemberManifest::load(&member, "gliclass-onnx").err(),
            Some("invalid GLiClass finder member".to_string()),
            "{label}: loader"
        );
        assert_eq!(
            fact_extraction_kit_providers::gliclass_runtime::GliclassRuntimeShape::for_package(&d, "gliclass-onnx").err(),
            Some(RuntimeFailure::UnsupportedPackage),
            "{label}: runtime shape"
        );
    }
}

#[test]
fn a_member_is_charged_its_measured_peak_or_else_its_installed_bytes() {
    let rows: Vec<(&str, fn(&Path), Result<(i64, i64), RuntimeFailure>, bool)> = vec![
        ("absent", |receipt| std::fs::remove_file(receipt).unwrap(), Ok((3_584_549, 3_584_549)), false),
        ("lab_only", |receipt| std::fs::write(receipt, r#"{"schema_version":1,"lab_only":true}"#).unwrap(), Ok((3_584_585, 3_584_585)), true),
        ("valid", |_| {}, Ok((3_584_601, MEMBER_PEAK_BYTES)), true),
        ("peak below installed", |receipt| std::fs::write(receipt, r#"{"schema_version":1,"measured_peak_bytes":1}"#).unwrap(),
            Ok((3_584_593, 3_584_593)), true),
        ("peak past the budget", |receipt| std::fs::write(receipt, r#"{"schema_version":1,"measured_peak_bytes":4611686018427387904}"#).unwrap(),
            Err(RuntimeFailure::ResourceDenied), true),
        #[cfg(unix)]
        ("dangling symlink", |receipt| {
            std::fs::remove_file(receipt).unwrap();
            std::os::unix::fs::symlink(receipt.with_file_name("absent.json"), receipt).unwrap();
        }, Err(RuntimeFailure::UnsupportedPackage), true),
    ];
    for (label, place, expected, joins) in rows {
        let root = ScratchDir::new("finders-receipt");
        let (dir, _) = test_package(root.path());
        let member = dir.join("factoid_gliclass");
        let files = gliclass_member_files(&member, "gliclass-onnx").unwrap();
        place(&member.join("export-receipt.json"));
        let charged = descriptor(&member, &files);
        assert_eq!(charged.as_ref().map(|d| (d.installed_bytes, d.estimated_peak_bytes)).map_err(|e| e.clone()), expected, "{label}");
        let validated = validate_package(&dir);
        match &expected {
            Ok(_) => {
                assert_eq!(validated, Ok(()), "{label}: install validation");
                assert_eq!(charged.unwrap().assets.iter().any(|a| a.name == "export-receipt.json"), joins, "{label}: receipt asset");
            }
            Err(RuntimeFailure::ResourceDenied) => assert_eq!(validated, Err("a finder member is refused (resourceDenied)".into()), "{label}"),
            Err(_) => assert_eq!(validated, Err("a finder member is refused (unsupportedPackage)".into()), "{label}"),
        }
    }
}

#[test]
fn an_onnx_arctic_member_is_described_from_its_folder_files() {
    let root = ScratchDir::new("finders-onnx-member");
    let (dir, _) = test_package(root.path());
    let arctic = arctic_descriptor(&dir).unwrap();
    assert_eq!(arctic.backend_abi, "onnx-arctic-selector-v1");
    assert_eq!(arctic.precision, "fp16");
    assert_eq!(arctic.architecture, "arctic-finder-member-v1");
    let names: Vec<&str> = arctic.assets.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["export-receipt.json", "member_manifest.json", "model.onnx", "model.onnx.data", "vocab.txt"]);
    let model_sha256 = format!("{:x}", sha2::Sha256::digest(model_naming_weights("model.onnx.data")));
    assert_eq!(arctic.checkpoint_revision, model_sha256);
    assert_eq!(arctic.tokenizer_hash, "");
    assert_eq!(arctic.validate_assets(), Ok(()));
    assert_eq!(validate_package(&dir), Ok(()));
}

#[test]
fn an_arctic_member_folder_outside_the_onnx_file_set_is_refused() {
    let cases: [(&str, fn(&Path)); 4] = [
        ("model.onnx naming absent weights", |member| std::fs::write(member.join("model.onnx"), model_naming_weights("absent.weights")).unwrap()),
        ("both tokenizer files", |member| std::fs::write(member.join("tokenizer.json"), "{}").unwrap()),
        ("neither tokenizer file", |member| std::fs::remove_file(member.join("vocab.txt")).unwrap()),
        ("a candle folder without model.onnx", |member| {
            for name in ["model.onnx", "model.onnx.data", "vocab.txt"] {
                std::fs::remove_file(member.join(name)).unwrap();
            }
            for name in ["model.safetensors", "tokenizer.json", "config.json"] {
                std::fs::write(member.join(name), "placeholder").unwrap();
            }
        }),
    ];
    for (label, rewrite) in cases {
        let root = ScratchDir::new("finders-onnx-file-set");
        let (dir, _) = test_package(root.path());
        rewrite(&dir.join("fact_arctic"));
        assert_eq!(arctic_descriptor(&dir).err(), Some(RuntimeFailure::AssetMismatch), "{label}");
        assert_eq!(validate_package(&dir).unwrap_err(), "a finder member is refused (assetMismatch)", "{label}");
    }
}

#[test]
fn an_arctic_member_with_an_unpinned_tokenizer_json_is_refused_by_the_pin() {
    let root = ScratchDir::new("finders-unpinned-tokenizer");
    let (dir, _) = test_package(root.path());
    let member = dir.join("fact_arctic");
    let vocab = std::fs::read(member.join("vocab.txt")).unwrap();
    std::fs::remove_file(member.join("vocab.txt")).unwrap();
    std::fs::write(member.join("tokenizer.json"), WORD_PIECE_JSON).unwrap();
    assert_eq!(onnx_arctic_member_files(&member), Err("invalid Arctic finder member".to_string()));
    assert_eq!(arctic_descriptor(&dir).err(), Some(RuntimeFailure::AssetMismatch));
    assert_eq!(validate_package(&dir).unwrap_err(), "a finder member is refused (assetMismatch)");
    std::fs::remove_file(member.join("tokenizer.json")).unwrap();
    std::fs::write(member.join("vocab.txt"), vocab).unwrap();
    let accepted = ["member_manifest.json", "model.onnx", "vocab.txt", "model.onnx.data"].map(String::from).to_vec();
    assert_eq!(onnx_arctic_member_files(&member), Ok(accepted));
}

#[test]
fn an_arctic_member_holding_selector_aimodel_is_unsupported() {
    let cases: [(&str, fn(&Path)); 2] = [
        ("onnx folder, selector.aimodel file", |member| std::fs::write(member.join("selector.aimodel"), "core ai").unwrap()),
        ("onnx folder, selector.aimodel directory", |member| std::fs::create_dir(member.join("selector.aimodel")).unwrap()),
    ];
    for (label, place) in cases {
        let root = ScratchDir::new("finders-aimodel");
        let (dir, _) = test_package(root.path());
        place(&dir.join("fact_arctic"));
        assert_eq!(arctic_descriptor(&dir).err(), Some(RuntimeFailure::UnsupportedPackage), "{label}");
        assert_eq!(validate_package(&dir).unwrap_err(), "a finder member is refused (unsupportedPackage)", "{label}");
    }
}

#[test]
fn a_gliclass_onnx_member_is_described_by_its_manifest_runtime_and_routed_to_onnx() {
    let root = ScratchDir::new("finders-onnx-gliclass");
    let dir = onnx_gliclass_package(root.path());
    let package = load_finder_package(&dir, None).unwrap();
    let descriptors = member_descriptors(&package).unwrap();
    let (name, d) = &descriptors[1];
    assert_eq!(name, "factoid_gliclass");
    assert_eq!((d.architecture.as_str(), d.backend_abi.as_str(), d.precision.as_str()), ("gliclass-onnx", "onnx-gliclass-v1", "fp16"));
    let names: Vec<&str> = d.assets.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["export-receipt.json", "member_manifest.json", "model.onnx", "model.onnx.data", "tokenizer.json"]);
    assert_eq!(d.checkpoint_revision, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(d.estimated_peak_bytes, MEMBER_PEAK_BYTES);
    let rows: [(&str, fn(&Path), &str, RuntimeFailure); 4] = [
        ("without model.onnx", |member| std::fs::remove_file(member.join("model.onnx")).unwrap(), "gliclass-onnx", RuntimeFailure::AssetMismatch),
        ("without tokenizer.json", |member| std::fs::remove_file(member.join("tokenizer.json")).unwrap(), "gliclass-onnx", RuntimeFailure::AssetMismatch),
        ("model.onnx naming absent weights", |member| std::fs::write(member.join("model.onnx"), model_naming_weights("absent.weights")).unwrap(), "gliclass-onnx", RuntimeFailure::AssetMismatch),
        ("a Core AI runtime", |_| {}, "gliclass-coreai", RuntimeFailure::UnsupportedPackage),
    ];
    for (case, setup, runtime, failure) in rows {
        let scratch = ScratchDir::new("finders-onnx-gliclass-refusal");
        let member = onnx_gliclass_package(scratch.path()).join("factoid_gliclass");
        setup(&member);
        assert_eq!(gliclass_member_files(&member, runtime).err(), Some(failure), "{case}");
    }
    let load = fact_extraction_kit_providers::fact_extraction_host_registration::fact_extraction_host_registration(|_| None).load;
    assert_eq!(load(d, None).err(), Some(model_runtime_kit::ModelHostError::Failed("unavailableBackend".into())));
}
