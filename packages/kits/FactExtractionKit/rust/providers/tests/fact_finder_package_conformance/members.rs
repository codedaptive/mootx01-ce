// codechi:test rit
use fact_extraction_kit::{FactExtractionError, FactFinderMember, FactTemplateSelector};
use fact_extraction_kit_providers::gliclass_runtime::{ClassTokenPooling, GliclassRuntimeShape};
use fact_extraction_kit_providers::{FactFinderPackage, FactFinderSelector};
use model_runtime_kit::{
    ClassificationRequest, ModelAsset, ModelPackageDescriptor, RuntimeClassification, RuntimeFailure,
};
use std::sync::Arc;

use super::support::package;

#[test]
fn a_members_incomplete_output_or_reserved_marker_is_refused() {
    let dir = package(&[], "gliclass-onnx");
    for (failure, expected) in [
        (RuntimeFailure::ReservedMarker, FactExtractionError::InvalidRequest("selector span holds a reserved GLiClass marker".into())),
        (RuntimeFailure::AssetMismatch, FactExtractionError::Unavailable("finder member: assetMismatch".into())),
        (RuntimeFailure::ResourceDenied, FactExtractionError::Unavailable("finder member: resourceDenied".into())),
        (
            RuntimeFailure::RequestLimitExceeded,
            FactExtractionError::NeedsSubdivision("finder member input exceeds its largest sequence length".into()),
        ),
    ] {
        let failing = FactFinderSelector::new(
            FactFinderPackage::load(dir.path(), None).unwrap(),
            Arc::new(move |_: &str, _: FactFinderMember, _: &ClassificationRequest| Err(failure.clone())),
        )
        .unwrap();
        assert_eq!(failing.find(&["age".to_string()]).unwrap_err(), expected);
    }
    let short = FactFinderSelector::new(
        FactFinderPackage::load(dir.path(), None).unwrap(),
        Arc::new(|_: &str, _: FactFinderMember, request: &ClassificationRequest| {
            Ok(RuntimeClassification { request_id: request.request_id, covered_labels: 0, scores: vec![], truncated: false })
        }),
    )
    .unwrap();
    assert_eq!(
        short.find(&["age".to_string()]).unwrap_err(),
        FactExtractionError::InferenceFailed("incomplete finder output".into())
    );
}

#[test]
fn a_gliclass_member_manifest_sets_the_runtime_shape() {
    let dir = package(&[], "gliclass-onnx");
    let descriptor = ModelPackageDescriptor {
        package_id: "p".into(),
        checkpoint_revision: "r".into(),
        assets: vec![ModelAsset::new(
            "member_manifest.json",
            dir.path().join("factoid_gliclass_plain_s42/member_manifest.json").display().to_string(),
            "0".repeat(64),
            1,
        )],
        tokenizer_hash: String::new(),
        architecture: "gliclass-onnx".into(),
        precision: "fp32".into(),
        backend_abi: "onnx-gliclass-v1".into(),
        adapter_version: "1".into(),
        supported_task_kinds: ["classification".into()].into(),
        languages: ["en".into()].into(),
        input_limit: 65_536,
        output_limit: 0,
        installed_bytes: 1,
        estimated_peak_bytes: 1,
    };
    assert_eq!(
        GliclassRuntimeShape::for_package(&descriptor, "gliclass-onnx").unwrap(),
        GliclassRuntimeShape { label_capacity: 2, sequence_length: 1088, temperature: 1.25, class_token_pooling: ClassTokenPooling::First }
    );
    assert_eq!(
        GliclassRuntimeShape::for_package(&descriptor, "gliclass-coreai").unwrap_err(),
        RuntimeFailure::UnsupportedPackage
    );
}
