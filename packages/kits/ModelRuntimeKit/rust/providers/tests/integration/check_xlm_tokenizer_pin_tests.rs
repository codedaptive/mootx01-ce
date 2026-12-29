// codechi:test zit
use crate::xlm_pin_fixture::{pinned_asset, replacing_once, write_fixture};
use model_runtime_kit::{check_xlm_tokenizer_pin, ModelPackageDescriptor, ModelRuntimeManager, RuntimeFailure, RuntimeHostPolicy};
use model_runtime_kit_providers::{LLMLinguaOnnxBackendFactory, LLMLinguaRuntimeTokenScorer};
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

#[test]
fn check_xlm_tokenizer_pin_gates_the_xlmr_scorer() {
    let base = pinned_asset();
    let first = replacing_once(&base, r#""prepend_scheme":"always""#, r#""prepend_scheme":"first""#).unwrap();
    let scorer = |path: &Path, architecture: &str| {
        let descriptor = ModelPackageDescriptor {
            package_id: "test".into(), checkpoint_revision: "test".into(),
            tokenizer_hash: "test".into(), architecture: architecture.into(),
            precision: "test".into(), backend_abi: "test".into(), adapter_version: "1".into(),
            supported_task_kinds: Default::default(), languages: Default::default(),
            input_limit: 0, output_limit: 0, installed_bytes: 0, estimated_peak_bytes: 0, assets: vec![],
        };
        let manager = Arc::new(ModelRuntimeManager::new(0, RuntimeHostPolicy::Inline,
            Arc::new(LLMLinguaOnnxBackendFactory::default()), 0));
        LLMLinguaRuntimeTokenScorer::new(manager, descriptor, path, "test").map(|_| ())
    };
    let pinned_path = write_fixture("wiring-pinned", &base);
    let first_path = write_fixture("wiring-first", &first);
    let outcomes = [
        scorer(&first_path, "llmlingua2-xlmr-onnx"),
        scorer(&first_path, "llmlingua2-mbert-onnx"),
        scorer(&pinned_path, "llmlingua2-xlmr-onnx"),
    ];
    std::fs::remove_file(&pinned_path).unwrap();
    std::fs::remove_file(&first_path).unwrap();
    assert!(matches!(outcomes, [Err(RuntimeFailure::AssetMismatch), Ok(()), Ok(())]), "{outcomes:?}");
}

#[test]
fn pinned_asset_loads_and_encodes_through_tokenizers() {
    let asset = pinned_asset();
    let tokenizer = tokenizers::Tokenizer::from_str(&asset).unwrap();
    let path = write_fixture("tokenizers-pinned", &asset);
    let pin = check_xlm_tokenizer_pin(&path);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(pin, Ok(()));
    assert_eq!(tokenizer.encode("a b", true).unwrap().get_ids(), [0, 4, 5, 2]);
}
