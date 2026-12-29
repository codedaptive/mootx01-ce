// codechi:test rit
//! `build_fact_extraction_cycle` provider selection on the Rust port: the
//! NuExtract selector with configured assets activates, the Apple selector stays inactive.

use aria_mcp::{build_fact_extraction_cycle, estate_registry::EstateRegistry};
use aria_mcp::process_model_runtime::native_package_fixtures::write_tiny_package;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};

use crate::scratch::ScratchDir;

#[test]
fn builder_selects_and_activates_only_nuextract_on_rust() {
    // The mootai child OnceLock is read by every extraction builder and process-model route.
    if crate::reexec::run_in_child() {
        return;
    }

    use aria_mcp::estate_registry::EstateOpening;

    let scratch = ScratchDir::new("aria-fec-selection");
    let onnx_asset = scratch.join(if cfg!(unix) { r"models\escaped" } else { "models" });
    assert!(onnx_asset.to_string_lossy().contains('\\'),
        "the model path must require JSON backslash escaping");
    write_tiny_package(&onnx_asset, 1_073_741_824);
    std::fs::write(
        scratch.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "fact_extraction": {
                "onnx_asset": onnx_asset,
                "tokenizer": onnx_asset.join("tokenizer.json"),
                "model_version": "test-v1"
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    let (coord, handle) = (registry.coord, registry.default.handle);
    {
        let coord_guard = coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::On,
                0,
            )
            .unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtractor,
                EstatePreferenceValue::Nuextract,
                0,
            )
            .unwrap();
    }
    // The Tiny requires an installed mootai child. This file is inert:
    // construction checks its Unix execute bits or only that it is a file on
    // Windows, plus a nonempty prefix; it does not start a process. The empty
    // transient estate must leave the installed child's launch counter at zero.
    {
        let stub = scratch.join("mootai");
        std::fs::write(&stub, "#!/bin/sh\nexit 1\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let child = model_runtime_kit::mootai_child::MootAIChild::new(
            &stub,
            vec!["serve".into()],
            model_runtime_kit::mootai_child::MootAIChildLimits::new(0, 0),
            None,
        )
        .expect("the stub passes the platform's file validation");
        aria_mcp::process_model_runtime::set_mootai_child(child);
    }
    let installed_child = aria_mcp::process_model_runtime::mootai_child()
        .expect("the test child is installed");
    let cycle = build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None)
        .expect("configured NuExtract must prepare signal 14");
    assert!(coord.lock().unwrap().registered_fact_extractor(&handle).is_none(),
        "construction must defer activation until the live preference gate runs");
    assert_eq!(cycle().expect("first enabled tick activates the configured provider"), 0,
        "an empty estate must extract nothing");
    assert_eq!(installed_child.child_launches(), 0,
        "an empty transient estate must never execute the child fixture");
    let registered = coord
        .lock()
        .unwrap()
        .registered_fact_extractor(&handle)
        .expect("NuExtract client registered");
    assert_eq!(registered.spec().provider_id, "nuextract-onnx-worker");

    let apple_registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    let (apple_coord, apple_handle) = (apple_registry.coord, apple_registry.default.handle);
    {
        let coord_guard = apple_coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &apple_handle,
                EstatePreferenceKey::FactExtractor,
                EstatePreferenceValue::Apple,
                0,
            )
            .unwrap();
    }
    assert!(
        build_fact_extraction_cycle(&apple_coord, apple_handle, Some(scratch.path()), None).is_none(),
        "Apple selector must fail quiet on the Rust product"
    );
}
