// codechi:test zit
use serde_json::json;
use model_runtime_kit::lora_fixture::LoraFixture;
use model_runtime_kit::{LoraAdapter, LoraBaseManifest, LoraRefusal, LoraTensor, load_lora_adapter, lora_zero_adapter, read_lora_base_manifest};

fn load(fixture: &LoraFixture) -> Result<LoraAdapter, LoraRefusal> {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("contact-pkg");
    fixture.write_adapter(&dir);
    load_lora_adapter(&dir, &base(fixture))
}

fn base(fixture: &LoraFixture) -> LoraBaseManifest {
    LoraBaseManifest::from_slice(fixture.base.to_string().as_bytes()).unwrap()
}

#[test]
fn loaded_tensors_follow_the_base_order_with_only_b_scaled() {
    let mut fixture = LoraFixture::tiny();
    fixture.tensors.reverse();
    let adapter = load(&fixture).unwrap();
    assert_eq!(adapter.tensors,
        LoraFixture::expected_tensors([0x3C00, 0x4001, 0x3C02, 0x4003, 0x3C04, 0x4005, 0x3C06, 0x4007]));
    assert_eq!((adapter.adapter_id.as_str(), adapter.rank, adapter.alpha), ("contact-v1", 2, 4.0));
    assert_eq!(adapter.templates, ["contact"]);
}

#[test]
fn installed_bytes_include_all_files_in_the_record() {
    let dir = tempfile::tempdir().unwrap();
    let fixture = LoraFixture::tiny();
    fixture.write_adapter(dir.path());
    let size = |name: &str| std::fs::metadata(dir.path().join(name)).unwrap().len() as i64;
    let package_files = size("adapter-manifest.json") + size("adapter.safetensors");

    std::fs::write(dir.path().join("notes.txt"), b"12345").unwrap();
    LoraFixture::write_install_record(dir.path(), &["adapter-manifest.json", "adapter.safetensors", "notes.txt"]);
    assert_eq!(load_lora_adapter(dir.path(), &base(&fixture)).unwrap().installed_bytes, package_files + 5);
}

#[test]
fn an_adapter_with_no_install_record_is_not_installed() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("contact-v1");
    let fixture = LoraFixture::tiny();
    fixture.write_adapter(&dir);
    std::fs::remove_file(dir.join("model-package.json")).ok();
    assert_eq!(load_lora_adapter(&dir, &base(&fixture)).unwrap_err(),
        LoraRefusal::AdapterNotInstalled { adapter: "contact-v1".into() });
}

#[test]
fn adapter_that_does_not_match_is_refused_at_load() {
    let adapter = || "contact-v1".to_string();
    let first = || "layers.0.q_proj.a".to_string();
    let rows: [(&str, fn(&mut LoraFixture), LoraRefusal); 6] = [
        ("another base", |fixture| fixture.adapter["base_checkpoint_sha256"] = json!("2".repeat(64)),
            LoraRefusal::BaseChecksumMismatch { adapter: adapter(), expected: "1".repeat(64), found: "2".repeat(64) }),
        ("file lacks a tensor", |fixture| { fixture.tensors.remove(0); },
            LoraRefusal::TensorNamesMismatch { adapter: adapter(), missing: vec![first()], unexpected: vec![] }),
        ("file holds another tensor", |fixture| {
            fixture.tensors.push(LoraTensor { name: "extra".into(), shape: vec![1], bits: vec![0] });
        }, LoraRefusal::TensorNamesMismatch { adapter: adapter(), missing: vec![], unexpected: vec!["extra".into()] }),
        ("file shape", |fixture| fixture.tensors[0].shape = vec![3, 2],
            LoraRefusal::ShapeMismatch { adapter: adapter(), tensor: first(), expected: vec![2, 3], found: vec![3, 2] }),
        ("file dtype", |fixture| fixture.tensor_dtype = "BF16".into(),
            LoraRefusal::UnsupportedDType { adapter: adapter(), tensor: first(), dtype: "BF16".into() }),
        ("file size", |fixture| { fixture.tensors[0].bits.pop(); },
            LoraRefusal::TensorSizeMismatch { adapter: adapter(), tensor: first() }),
    ];
    for (case, break_field, expected) in rows {
        let mut fixture = LoraFixture::tiny();
        break_field(&mut fixture);
        assert_eq!(load(&fixture), Err(expected), "{case}");
    }
}

#[test]
fn missing_package_file_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("contact-pkg");
    let fixture = LoraFixture::tiny();
    fixture.write_adapter(&dir);
    std::fs::remove_file(dir.join("adapter.safetensors")).unwrap();
    assert_eq!(load_lora_adapter(&dir, &base(&fixture)), Err(LoraRefusal::MalformedManifest {
        adapter: "contact-pkg".into(), reason: "install record: model package is missing adapter.safetensors".into(),
    }));
}

#[test]
fn zero_adapter_binds_all_zero_tensors_for_every_base_input() {
    assert_eq!(lora_zero_adapter(&base(&LoraFixture::tiny())), LoraAdapter {
        adapter_id: "zero".into(), rank: 0, alpha: 0.0, templates: vec![], tensors: LoraFixture::expected_tensors([0; 8]), installed_bytes: 0,
    });
}

#[test]
fn base_manifest_is_read_from_the_package_root() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(read_lora_base_manifest(dir.path()), Err(LoraRefusal::MalformedBaseManifest { .. })));

    LoraFixture::tiny().write_base(dir.path());
    assert_eq!(read_lora_base_manifest(dir.path()).unwrap().adapter_inputs.len(), 8);

    std::fs::write(dir.path().join("model.bin"), b"weights").unwrap();
    LoraFixture::write_install_record(dir.path(), &["model.bin"]);
    assert_eq!(read_lora_base_manifest(dir.path()), Err(LoraRefusal::MalformedBaseManifest {
        reason: "install record: model package holds base-manifest.json, which its record does not list".into(),
    }));
    std::fs::remove_file(dir.path().join("base-manifest.json")).unwrap();
    assert_eq!(read_lora_base_manifest(dir.path()), Err(LoraRefusal::MalformedBaseManifest {
        reason: "base-manifest.json is not listed in the install record".into(),
    }));

    LoraFixture::tiny().write_base(dir.path());
    LoraFixture::write_install_record(dir.path(), &["base-manifest.json", "model.bin"]);
    assert_eq!(read_lora_base_manifest(dir.path()).unwrap().adapter_inputs.len(), 8);
}

#[test]
fn install_record_is_verified_before_the_adapter_is_parsed() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("pkg");
    let fixture = LoraFixture::tiny();
    fixture.write_adapter(&dir);
    LoraFixture::write_install_record(&dir, &["adapter-manifest.json", "adapter.safetensors"]);
    std::fs::remove_file(dir.join("adapter-manifest.json")).unwrap();
    assert_eq!(load_lora_adapter(&dir, &base(&fixture)), Err(LoraRefusal::MalformedManifest {
        adapter: "pkg".into(), reason: "install record: model package is missing adapter-manifest.json".into(),
    }));
}

#[test]
fn install_record_must_list_both_adapter_files() {
    let fixture = LoraFixture::tiny();
    for (listed, missing, reason) in [
        ("adapter.safetensors", "adapter-manifest.json", "adapter-manifest.json is not listed in the install record"),
        ("adapter-manifest.json", "adapter.safetensors", "adapter.safetensors is not listed in the install record"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("pkg");
        fixture.write_adapter(&dir);
        std::fs::remove_file(dir.join(missing)).unwrap();
        LoraFixture::write_install_record(&dir, &[listed]);
        assert_eq!(load_lora_adapter(&dir, &base(&fixture)), Err(LoraRefusal::MalformedManifest {
            adapter: "pkg".into(), reason: reason.into(),
        }));
    }
}

#[test]
fn other_manifest_names_are_not_read() {
    let fixture = LoraFixture::tiny();
    for name in ["runtime-lora-v1.json", "adapter.json"] {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("pkg");
        fixture.write_adapter(&dir);
        std::fs::rename(dir.join("adapter-manifest.json"), dir.join(name)).unwrap();
        LoraFixture::write_install_record(&dir, &[name, "adapter.safetensors"]);
        assert_eq!(load_lora_adapter(&dir, &base(&fixture)), Err(LoraRefusal::MalformedManifest {
            adapter: "pkg".into(), reason: "adapter-manifest.json is not listed in the install record".into(),
        }));
    }
}
