// codechi:test zit
use corpus_kit::encoder::EncoderModelSpec;
use model_runtime_kit::{ModelComputeUnit, ModelHostError, ModelHostLoaders};

use corpus_kit_providers::hosting::{arctic_spec, span_encoder_loader_for};
use crate::scratch::ScratchDir;

#[test]
fn span_encoder_loaders_use_the_hosted_spec() {
    let scratch = ScratchDir::new("span-encoder-loader-spec");
    std::fs::write(scratch.join("vocab.txt"), b"abc").unwrap();
    let custom = EncoderModelSpec {
        model_id: "custom-w60".into(),
        tokenizer_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        ..EncoderModelSpec::floor()
    };
    let mut loaders = ModelHostLoaders::default();
    loaders.span_encoders.insert(arctic_spec().model_id, span_encoder_loader_for(arctic_spec(), scratch.path().to_path_buf()));
    loaders.span_encoders.insert(custom.model_id.clone(), span_encoder_loader_for(custom, scratch.path().to_path_buf()));
    for (model, expected_hash) in [
        ("arctic-embed-s-w60", "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3"),
        ("custom-w60", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
    ] {
        match loaders.span_encoders.get(model).unwrap()(model, ModelComputeUnit::Cpu) {
            Err(ModelHostError::Failed(message)) => assert_eq!(
                message,
                format!("encoder tokenizer mismatch: expected sha256 {expected_hash}, vocab.txt hashes ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
                "{model}"
            ),
            _ => panic!("{model}: expected a tokenizer mismatch failure"),
        }
    }
}
