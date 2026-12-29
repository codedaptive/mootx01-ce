use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::{ModelHost, ModelHostError, ModelHostLoaders};
use crate::{ModelPackageDescriptor, quiet_backend::Quiet};

#[test]
fn load_backend_rejects_zero_input_limit_before_loading() {
    let mut descriptor: ModelPackageDescriptor = serde_json::from_value(serde_json::json!({
        "packageID": "p", "checkpointRevision": "r", "assets": [], "tokenizerHash": "",
        "architecture": "a", "precision": "fp16", "backendABI": "b", "adapterVersion": "a",
        "supportedTaskKinds": ["classification"], "languages": ["en"], "inputLimit": 0,
        "outputLimit": 0, "installedBytes": 0, "estimatedPeakBytes": 1
    })).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();

    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(Box::new(move |_, _| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok((Box::new(Quiet), None))
        })),
        ..Default::default()
    });
    let result = host.load_backend(&descriptor, None);
    assert_eq!(
        (result, calls.load(Ordering::SeqCst)),
        (Err(ModelHostError::Failed("unsupportedPackage".into())), 0)
    );
}
