// codechi:test zit
use corpus_kit::encoder::CrossEncoderProfile;
use model_runtime_kit::{ModelComputeUnit, ModelHostError, ModelHostLoaders};

use corpus_kit_providers::hosting::{pair_scorer_loader, pair_scorer_loader_for, PAIR_SCORER_MODEL_ID};
use crate::scratch::ScratchDir;

#[test]
fn pair_scorer_loaders_use_the_hosted_profile() {
    let scratch = ScratchDir::new("pair-scorer-loader-profile");
    std::fs::write(scratch.join("vocab.txt"), b"abc").unwrap();
    let profile = CrossEncoderProfile {
        model_id: "CEM-ms-marco-minilm-l6-onnx-fp16-hilo-even".into(),
        tokenizer_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        ..CrossEncoderProfile::minilm_l6()
    };
    let mut loaders = ModelHostLoaders::default();
    loaders.pair_scorers.insert(profile.model_id.clone(), pair_scorer_loader_for(profile, scratch.path().to_path_buf()));
    loaders.pair_scorers.insert(PAIR_SCORER_MODEL_ID.into(), pair_scorer_loader(scratch.path().to_path_buf()));
    for (model, expected_hash) in [
        ("CEM-ms-marco-minilm-l6-onnx-fp16-hilo-even", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        ("ms-marco-minilm-l6-cross-v1", "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3"),
    ] {
        let result = loaders.pair_scorers.get(model).unwrap()(model, ModelComputeUnit::Cpu);
        match result {
            Err(ModelHostError::Failed(message)) => assert_eq!(
                message,
                format!("encoder tokenizer mismatch: expected sha256 {expected_hash}, vocab.txt hashes ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
                "{model}"
            ),
            _ => panic!("{model}: expected a tokenizer mismatch failure"),
        }
    }
}
