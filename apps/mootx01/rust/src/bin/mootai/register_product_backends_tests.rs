// codechi:test rit
use super::*;

fn descriptor(architecture: &str, adapter_version: &str) -> ModelPackageDescriptor {
    ModelPackageDescriptor {
        package_id: "p".into(), checkpoint_revision: "r".into(), assets: Vec::new(),
        tokenizer_hash: String::new(), architecture: architecture.into(), precision: "fp32".into(),
        backend_abi: "onnx-gliclass-v1".into(), adapter_version: adapter_version.into(),
        supported_task_kinds: ["classification".into()].into(), languages: ["en".into()].into(),
        input_limit: 1, output_limit: 0, installed_bytes: 0, estimated_peak_bytes: 1,
    }
}

#[test]
fn each_package_routes_to_its_one_loader() {
    let mut loaders = ModelHostLoaders::default();
    register_product_backends(&mut loaders);
    let registration = |name: &str| loaders.backend_registrations.iter()
        .find(|registration| registration.name == name)
        .map(|registration| &registration.load)
        .unwrap_or_else(|| panic!("the host registers {name}"));
    let catch_all = loaders.backends.as_ref().expect("the host has a catch-all loader");
    let rows = [
        ("Arctic selector", "arctic-cls-multihead-v1", registration("fact-extraction-candle")),
        ("GLiClass ONNX package without a member manifest", "gliclass-onnx", catch_all),
        ("NuExtract ONNX Tiny", "nuextract-onnx-tiny", registration("nuextract-onnx-tiny")),
    ];
    for (name, architecture, expected) in rows {
        let routed = loaders.backend_loader_for(&descriptor(architecture, "1")).expect("one loader serves the package");
        assert!(std::ptr::eq(routed, expected), "{name}: routed to the wrong loader");
    }
}

/// The selector's template-library digest is the one its adapter version
/// carries after `arctic-selected-tiny-v2:`; none when missing or empty.
#[test]
fn the_selector_library_digest_comes_from_the_adapter_version() {
    let rows = [
        ("arctic-selected-tiny-v2:abc123", Some("abc123")),
        ("arctic-selected-tiny-v2:", None),
        ("1", None),
    ];
    for (adapter_version, expected) in rows {
        assert_eq!(selector_library_digest(&descriptor("arctic-cls-multihead-v1", adapter_version)).as_deref(), expected,
                   "{adapter_version}");
    }
}
