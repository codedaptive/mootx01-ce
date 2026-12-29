//! Base and adapter installs place verified records without setting fact extraction,
//! and refuse incorrect identities and unsupported runtimes.
//! Integration kind: the real binary, real files and tar subprocesses.

#[path = "../support/onnx_tarball.rs"]
mod onnx_tarball;
#[path = "../support/run_bounded.rs"]
mod run_bounded;
#[path = "../support/scratch.rs"]
mod scratch;

use model_runtime_kit::{lora_fixture::LoraFixture, InstalledModelPackage};
use onnx_tarball::tarball_of;
use run_bounded::run_bounded;
use scratch::ScratchDir;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::ExitStatus;

struct Packages {
    root: ScratchDir,
    base: Value,
    adapter: Value,
    base_weights: String,
    adapter_weights: String,
    tensor_sha: String,
}

fn packages() -> Packages {
    let root = ScratchDir::new("models-install-base-adapter");
    for dir in ["home", "data", "base", "adapter"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let fixture = LoraFixture::tiny();
    let tensor = fixture.tensor_file();
    let tensor_sha = format!("{:x}", Sha256::digest(&tensor));
    let base_weights = format!("lora-base@{}", "1".repeat(64));
    let adapter_weights = format!("contact-v1@{tensor_sha}");
    std::fs::write(root.join("base/base-manifest.json"), fixture.base.to_string()).unwrap();
    std::fs::write(root.join("adapter/adapter-manifest.json"), fixture.adapter.to_string()).unwrap();
    std::fs::write(root.join("adapter/adapter.safetensors"), tensor).unwrap();

    let (base_tar, base_pins) = tarball_of(&root, "base-package", &root.join("base"));
    let (adapter_tar, adapter_pins) = tarball_of(&root, "adapter-package", &root.join("adapter"));
    let pins = |files: &[model_runtime_kit::PinnedFile]| -> Vec<Value> {
        files.iter().map(|f| json!({"path": f.path, "sha256": f.sha256, "bytes": f.bytes})).collect()
    };
    let entry = |id: &str, kind: &str, runtime: &str, tar: &Path,
                 files: &[model_runtime_kit::PinnedFile], weights: &str| {
        json!({"id": id, "kind": kind, "runtime": runtime, "url": format!("file://{}", tar.display()),
            "sha256": format!("{:x}", Sha256::digest(std::fs::read(tar).unwrap())),
            "weights_id": weights, "files": pins(files)})
    };
    let base = entry("lora-base-onnx", "base", "onnx", &base_tar, &base_pins, &base_weights);
    let adapter = entry("contact-v1-onnx", "adapter", "onnx", &adapter_tar, &adapter_pins, &adapter_weights);
    Packages { root, base, adapter, base_weights, adapter_weights, tensor_sha }
}

fn with(entry: &Value, changes: &[(&str, Value)]) -> Value {
    let mut entry = entry.clone();
    for (key, value) in changes { entry[*key] = value.clone(); }
    entry
}

fn install(root: &Path, packages: Vec<Value>, selection: &str) -> (ExitStatus, String, String) {
    let manifest = root.join("models.json");
    std::fs::write(&manifest, json!({"schema_version": 1, "packages": packages}).to_string()).unwrap();
    run_bounded(root, &["models", "install", selection, "--manifest", manifest.to_str().unwrap(),
        "--db", root.join("estate").to_str().unwrap()], false)
}

fn fact_extraction(settings: &Path) -> Option<Value> {
    let config = settings.join("config.json");
    if !config.exists() { return None; }
    let value: Value = serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
    value.get("fact_extraction").cloned()
}

fn install_case(id: &str) {
    let Packages { root, base, adapter, base_weights, adapter_weights, tensor_sha } = packages();
    let wrong_weights = format!("contact-v1@{}", "0".repeat(64));
    let settings = root.join("estate");
    let before = fact_extraction(&settings);
    let (status, stdout, stderr) = install(&root, vec![
        with(&base, &[("id", json!("lora-base-coreai")), ("runtime", json!("coreai"))]),
        with(&adapter, &[("id", json!("contact-v1-coreai")), ("runtime", json!("coreai"))]),
        with(&adapter, &[("id", json!("contact-v1-wrong")), ("weights_id", json!(wrong_weights))]),
        base, adapter,
    ], id);
    let target = settings.join("models").join(id);
    match id {
        "lora-base-onnx" | "contact-v1-onnx" => {
            assert!(status.success(), "{id}: {stdout}\n{stderr}");
            let record = InstalledModelPackage::read(&target).unwrap().unwrap();
            let (kind, weights) = if id == "lora-base-onnx" {
                ("base", &base_weights)
            } else { ("adapter", &adapter_weights) };
            assert_eq!(record.kind, kind);
            assert_eq!(&record.weights_id, weights);
            assert_eq!(before, None);
            assert_eq!(fact_extraction(&settings), before);
        }
        "contact-v1-wrong" => {
            assert!(!status.success(), "{stdout}\n{stderr}");
            let reason = format!("the package's weights digest {tensor_sha} differs from the manifest's weights_id {wrong_weights}");
            assert!(format!("{stdout}{stderr}").contains(&reason), "{stdout}\n{stderr}");
            assert!(!target.exists());
        }
        "lora-base-coreai" => {
            assert!(!status.success(), "{stdout}\n{stderr}");
            assert!(format!("{stdout}{stderr}").contains("coreai runtime"), "{stdout}\n{stderr}");
        }
        _ => unreachable!(),
    }
}

#[test]
fn install_defaults_base_and_adapters() {
    let Packages { root, base, adapter, base_weights, adapter_weights, .. } = packages();
    let default = ("default", json!(true));
    let (status, stdout, stderr) = install(&root, vec![
        with(&adapter, &[default.clone()]),
        with(&adapter, &[("id", json!("contact-v2-onnx")), default.clone()]),
        with(&base, &[("id", json!("lora-base-coreai")), ("runtime", json!("coreai")), default.clone()]),
        with(&base, &[default]),
    ], "--defaults");
    assert!(status.success(), "{stdout}\n{stderr}");
    let settings = root.join("estate");
    for (id, kind, weights) in [
        ("lora-base-onnx", "base", &base_weights),
        ("contact-v1-onnx", "adapter", &adapter_weights),
        ("contact-v2-onnx", "adapter", &adapter_weights),
    ] {
        let record = InstalledModelPackage::read(&settings.join("models").join(id)).unwrap()
            .unwrap_or_else(|| panic!("{id} has no record: {stdout}\n{stderr}"));
        assert_eq!((record.kind.as_str(), &record.weights_id), (kind, weights), "{id}");
    }
    assert!(!settings.join("models/lora-base-coreai").exists());
    assert_eq!(fact_extraction(&settings), None);
}

macro_rules! install_cases {
    ($($name:ident => $id:literal),* $(,)?) => { $(
        #[test]
        fn $name() { install_case($id); }
    )* };
}
install_cases! {
    install_base_onnx => "lora-base-onnx",
    install_adapter_onnx => "contact-v1-onnx",
    refuse_wrong_adapter_weights => "contact-v1-wrong",
    refuse_coreai_base => "lora-base-coreai",
}
