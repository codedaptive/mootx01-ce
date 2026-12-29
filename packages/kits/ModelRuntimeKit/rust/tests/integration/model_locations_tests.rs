// codechi:test zit
// `ModelPackageDescriptor::model_locations` over hand-written asset lists; no file is read.
use model_runtime_kit::{ModelAsset, ModelPackageDescriptor, RuntimeFailure};
use serde_json::json;
use std::ffi::OsStr;

fn descriptor(assets: &[(&str, &str)]) -> ModelPackageDescriptor {
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(&json!({"packageID":"package",
        "checkpointRevision":"r", "assets":[], "tokenizerHash":"", "architecture":"a", "precision":"fp16",
        "backendABI":"b", "adapterVersion":"v", "supportedTaskKinds":["classification"], "languages":["en"],
        "inputLimit":1, "outputLimit":0, "installedBytes":0, "estimatedPeakBytes":1}).to_string()).unwrap();
    descriptor.assets = assets.iter().map(|(name, path)| ModelAsset::new(*name, *path, "", 0)).collect();
    descriptor
}

#[test]
fn model_locations_reads_the_model_directory_and_tokenizer_from_assets() {
    let tokenizer = ("tokenizer.json", "/pkg/tok/tokenizer.json");
    for (row, assets, expected) in [
        ("found", vec![("model/weights.bin", "/pkg/m/weights.bin"), tokenizer],
            Ok(("/pkg/m/", "/pkg/tok/tokenizer.json"))),
        ("directory from a nested member", vec![tokenizer, ("model/sub/weights.bin", "/pkg/m/sub/weights.bin")],
            Ok(("/pkg/m/", "/pkg/tok/tokenizer.json"))),
        ("first of each wins", vec![("model/a.bin", "/pkg/one/a.bin"), ("tokenizer.json", "/pkg/first.json"),
            ("model/b.bin", "/pkg/two/b.bin"), ("tokenizer.json", "/pkg/second.json")],
            Ok(("/pkg/one/", "/pkg/first.json"))),
        ("tokenizer missing", vec![("model/weights.bin", "/pkg/m/weights.bin")], Err(RuntimeFailure::AssetMismatch)),
        ("model member missing", vec![tokenizer, ("weights.bin", "/pkg/m/weights.bin")],
            Err(RuntimeFailure::AssetMismatch)),
        ("suffix mismatch", vec![("model/weights.bin", "/pkg/m/other.bin"), tokenizer],
            Err(RuntimeFailure::AssetMismatch)),
    ] {
        let actual = descriptor(&assets).model_locations();
        let actual = actual.as_ref().map(|(model, tokenizer)| (model.as_os_str(), tokenizer.as_os_str()));
        let expected = expected.map(|(model, tokenizer)| (OsStr::new(model), OsStr::new(tokenizer)));
        assert_eq!(actual, expected.as_ref().map(|pair| *pair), "{row}");
    }
}
