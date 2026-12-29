use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::{load_registered_backend, BackendRegistration};
use crate::{ModelPackageDescriptor, RuntimeFailure};
use crate::quiet_backend::Quiet;

#[test]
fn load_registered_backend_refuses_an_invalid_identity_before_any_loader() {
    for (identity, matching, should_load) in [
        ("underived", true, false),
        ("underived", false, false),
        ("zero_limit", true, false),
        ("zero_limit", false, false),
        ("valid", true, true),
    ] {
        let mut descriptor: ModelPackageDescriptor = serde_json::from_value(serde_json::json!({
            "packageID": "p", "checkpointRevision": "r", "assets": [], "tokenizerHash": "",
            "architecture": "a", "precision": "fp16", "backendABI": "b", "adapterVersion": "a",
            "supportedTaskKinds": ["classification"], "languages": ["en"], "inputLimit": 1,
            "outputLimit": 0, "installedBytes": 0, "estimatedPeakBytes": 1
        })).unwrap();
        if identity == "zero_limit" { descriptor.input_limit = 0; }
        if identity != "underived" { descriptor.package_id = descriptor.derived_package_id().unwrap(); }
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = calls.clone();
        let registrations = if matching { vec![BackendRegistration {
            name: "matching".into(),
            matches: Box::new(|_| true),
            load: Box::new(move |_, _| {
                counted.fetch_add(1, Ordering::SeqCst);
                Ok((Box::new(Quiet), None))
            }),
        }] } else { vec![] };
        let result = load_registered_backend(&registrations, None, &descriptor, None);
        if should_load {
            assert!(matches!(result, Some(Ok(_))), "{identity} matching={matching}");
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        } else {
            assert!(matches!(result, Some(Err(RuntimeFailure::UnsupportedPackage))), "{identity} matching={matching}");
            assert_eq!(calls.load(Ordering::SeqCst), 0);
        }
    }
}
