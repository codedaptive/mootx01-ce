// codechi:test zit
use super::*;
use crate::protocol::WorkerRequest;
use crate::quiet_backend::Quiet;
use crate::{ModelHost, ModelHostLoaders, ModelPackageDescriptor};

const DESCRIPTOR: &str = r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"llmlingua2-mbert-onnx","precision":"fp16","backendABI":"onnx-llmlingua2-token-scores-v2","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],"inputLimit":512,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}"#;

fn request(json: serde_json::Value) -> WorkerRequest { serde_json::from_str(&json.to_string()).unwrap() }

#[test]
fn a_classifier_load_refused_on_identity_takes_no_slot() {
    let mut valid: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    valid.assets.push(crate::ModelAsset::new("asset", "/m/asset", "0".repeat(64), 0));
    valid.package_id = valid.derived_package_id().unwrap();
    let mut invalid = valid.clone();
    invalid.assets[0].path = "asset".into();
    let mut results = Vec::new();
    for (name, running, is_refused) in [("fresh refused", false, true), ("running refused", true, true),
                                         ("fresh valid", false, false)] {
        let host = ModelHost::new(ModelHostLoaders {
            backends: Some(Box::new(|_, _| Ok((Box::new(Quiet), None)))), ..Default::default() });
        if running {
            let load = request(serde_json::json!({"protocolVersion": 6, "requestId": 1,
                "classifierLoad": {"descriptor": &valid}}));
            assert_eq!(answer(&load, &host).acknowledged_package_id.as_deref(), Some(valid.package_id.as_str()));
        }
        let load = request(serde_json::json!({"protocolVersion": 6, "requestId": 2,
            "classifierLoad": {"descriptor": if is_refused { &invalid } else { &valid }}}));
        let takes_slot = unit_for(&load, &host).is_some();
        let answered = if is_refused {
            let response = answer(&load, &host);
            Some((response.runtime_failure, response.error, response.error_code))
        } else {
            None
        };
        results.push((name, takes_slot, answered));
    }
    let refused = Some((Some("unsupportedPackage".to_string()), Some("unsupportedPackage".to_string()), None));
    assert_eq!(results, [("fresh refused", false, refused.clone()), ("running refused", false, refused),
        ("fresh valid", true, None)]);
}
