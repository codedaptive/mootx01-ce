// codechi:test zut
use std::collections::HashSet;
use super::lora_refusal_table::lora_refusal_table;
use super::LoraRefusal::*;

#[test]
fn refusal_text_matches_every_shared_vector_once() {
    let mut seen = HashSet::new();
    for (case, refusal, text) in lora_refusal_table() {
        let name = match &refusal {
            MalformedBaseManifest { .. } => "malformedBaseManifest",
            MissingAdapterId { .. } => "missingAdapterID",
            MalformedManifest { .. } => "malformedManifest",
            BaseChecksumMismatch { .. } => "baseChecksumMismatch",
            ProjectionListMismatch { .. } => "projectionListMismatch",
            TensorNamesMismatch { .. } => "tensorNamesMismatch",
            ShapeMismatch { .. } => "shapeMismatch",
            UnsupportedDType { .. } => "unsupportedDType",
            RankMismatch { .. } => "rankMismatch",
            TensorSizeMismatch { .. } => "tensorSizeMismatch",
            MalformedTensorFile { .. } => "malformedTensorFile",
            AdapterNotInstalled { .. } => "adapterNotInstalled",
            NoAdapter { .. } => "noAdapter",
            ResourceDenied { .. } => "resourceDenied",
            AdapterInputInStep { .. } => "adapterInputInStep",
        };
        assert_eq!(case, name);
        assert!(seen.insert(name), "{case}");
        assert_eq!(refusal.to_string(), text, "{case}");
    }
    assert_eq!(seen, HashSet::from([
        "malformedBaseManifest", "missingAdapterID", "malformedManifest", "baseChecksumMismatch",
        "projectionListMismatch", "tensorNamesMismatch", "shapeMismatch", "unsupportedDType",
        "rankMismatch", "tensorSizeMismatch", "malformedTensorFile", "adapterNotInstalled",
        "noAdapter", "resourceDenied", "adapterInputInStep",
    ]));
}
