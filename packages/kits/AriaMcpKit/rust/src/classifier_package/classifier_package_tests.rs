// codechi:test rit
use super::classifier_descriptor;
use crate::test_scratch::ScratchDir;
use model_runtime_kit::RuntimeFailure;

const WEIGHTS: &str = "FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5.weights";
const VALID: &[u8] = br#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#;

fn classifier_fixture(name: &str) -> ScratchDir {
    let root = ScratchDir::new(name);
    let folder = root.join("lattice-classifier");
    std::fs::create_dir_all(folder.join("nested")).unwrap();
    for name in ["model.onnx", WEIGHTS, "tokenizer.json"] {
        std::fs::write(folder.join(name), format!("fixture {name}")).unwrap();
    }
    write_config(&root, serde_json::json!(folder.join("model.onnx")));
    root
}

fn write_config(root: &ScratchDir, model: serde_json::Value) {
    std::fs::write(root.join("config.json"), serde_json::to_vec(&serde_json::json!({"fact_extraction": {
        "classifier_onnx_asset": model, "classifier_version": "v1"}})).unwrap()).unwrap();
}

fn receipt(root: &ScratchDir) -> std::path::PathBuf {
    root.join("lattice-classifier").join("model.onnx.export-receipt.json")
}

#[test]
fn the_classifier_is_charged_its_measured_receipt() {
    let rows: [(&str, Option<&[u8]>, Result<(i64, i64), RuntimeFailure>, bool); 6] = [
        ("no receipt", None, Ok((118, 118)), false),
        ("lab_only", Some(br#"{"schema_version":1,"lab_only":true}"#), Ok((154, 154)), true),
        ("valid", Some(VALID), Ok((192, 300_000_000)), true),
        ("peak below installed", Some(br#"{"schema_version":1,"measured_peak_bytes":1}"#), Ok((162, 162)), true),
        ("peak past the budget", Some(br#"{"schema_version":1,"measured_peak_bytes":4611686018427387904}"#), Err(RuntimeFailure::ResourceDenied), true),
        ("dotted model path", Some(VALID), Ok((118, 118)), false),
    ];
    for (label, text, expected, joins) in rows {
        let root = classifier_fixture(&format!("classifier-receipt-{}", label.replace(' ', "-")));
        if label == "dotted model path" {
            write_config(&root, serde_json::json!(root.join("lattice-classifier").join(".").join("model.onnx")));
        }
        if let Some(text) = text {
            std::fs::write(receipt(&root), text).unwrap();
        }
        let described = classifier_descriptor(root.path());
        assert_eq!(described.as_ref().map(|d| (d.installed_bytes, d.estimated_peak_bytes)).map_err(Clone::clone), expected, "{label}");
        let Ok(descriptor) = described else { continue };
        let asset = descriptor.assets.iter().find(|a| a.name == "export-receipt.json");
        assert_eq!(asset.map(|a| a.path.clone()), joins.then(|| receipt(&root).display().to_string()), "{label}: receipt asset");
        descriptor.validate_assets().unwrap();
    }
}

#[test]
fn the_classifier_assets_are_its_folder_files() {
    let rows: [(&str, fn(&ScratchDir), Result<Vec<&str>, RuntimeFailure>); 5] = [
        ("fgz folder", |_| {},
            Ok(vec![WEIGHTS, "model.onnx", "tokenizer.json", "export-receipt.json"])),
        ("no tokenizer", |root| std::fs::remove_file(root.join("lattice-classifier").join("tokenizer.json")).unwrap(),
            Err(RuntimeFailure::AssetMismatch)),
        ("relative model path", |root| write_config(root, serde_json::json!("lattice-classifier/model.onnx")),
            Err(RuntimeFailure::AssetMismatch)),
        ("model path ending in a dot", |root| write_config(root,
            serde_json::json!(format!("{}/.", root.join("lattice-classifier").join("model.onnx").display()))),
            Err(RuntimeFailure::AssetMismatch)),
        ("model path ending in a dot and slash", |root| write_config(root,
            serde_json::json!(format!("{}/./", root.join("lattice-classifier").join("model.onnx").display()))),
            Err(RuntimeFailure::AssetMismatch)),
    ];
    for (label, change, expected) in rows {
        let root = classifier_fixture(&format!("classifier-folder-{}", label.replace(' ', "-")));
        std::fs::write(receipt(&root), VALID).unwrap();
        change(&root);
        let names = classifier_descriptor(root.path())
            .map(|descriptor| descriptor.assets.iter().map(|a| a.name.clone()).collect::<Vec<_>>());
        assert_eq!(names, expected.map(|names| names.into_iter().map(String::from).collect()), "{label}");
    }
}

#[test]
fn the_classifier_descriptor_is_the_lattice_package() {
    let root = classifier_fixture("classifier-lattice");
    std::fs::write(receipt(&root), VALID).unwrap();
    let Ok(descriptor) = classifier_descriptor(root.path()) else { panic!("valid descriptor") };
    assert_eq!(descriptor.architecture, "fdc-lattice-gliclass-onnx");
    let registrations = crate::process_model_runtime::backend_registrations();
    let matching: Vec<_> = registrations.iter().filter(|registration| (registration.matches)(&descriptor)).collect();
    assert_eq!(matching.len(), 1);
    assert_eq!(matching[0].name, "fdc-lattice-gliclass-onnx");
    assert!(crate::process_model_runtime::child_hosts(&descriptor));
}
