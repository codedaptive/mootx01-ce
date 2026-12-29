use model_runtime_kit::ModelPackageDescriptor;
use serde_json::json;

pub fn descriptor() -> ModelPackageDescriptor {
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(&json!({"packageID":"", "checkpointRevision":"r", "assets":[],
        "tokenizerHash":"", "architecture":"a", "precision":"fp16", "backendABI":"b", "adapterVersion":"v",
        "supportedTaskKinds":["classification"], "languages":["en"], "inputLimit":1, "outputLimit":0,
        "installedBytes":0, "estimatedPeakBytes":1}).to_string()).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}
