use std::path::Path;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, PlacementUnit};
use corpus_kit_providers::{OnnxMiniLMProvider, VOCABULARY_FILE_NAME};
use engram_lib::Engram;
use synapsekit::EmbeddingProvider;

use crate::assert_norm_within_reference::assert_norm_within_reference;
use crate::cosine::cosine;
use crate::onnx_assets_root::onnx_assets_root;
use crate::scratch::ScratchDir;
use crate::vem_fixture::vem_fixture;

const MODEL_ID: &str = "onnx-minilm-l6-v2";
const MODEL_VERSION: &str = "MiniLM-L6-v2-r1_l256";
const MINILM_DIMENSION: usize = 384;
const FIXTURE_COSINE_FLOOR: f32 = 0.9997;
const FLOOR_TOKENIZER_HASH: &str = "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3";
const PAIR_TEXT: &str = "embed pair consistency check";

fn altered_vocabulary_copy(model_dir: &Path) -> ScratchDir {
    let scratch = ScratchDir::new("minilm-vocab-mismatch");
    let mut vocab = std::fs::read(model_dir.join(VOCABULARY_FILE_NAME)).expect("vocab.txt must read");
    vocab.extend_from_slice(b"[ALTERED]\n");
    std::fs::write(scratch.join(VOCABULARY_FILE_NAME), vocab).expect("the altered vocab.txt must write");
    scratch
}

#[test]
fn onnx_minilm_provider_embeds_through_the_floor_graph() {
    let Some(root) = onnx_assets_root("onnx_minilm_provider_live", "the MiniLM provider test") else { return; };
    let model_dir = root.join(EncoderModelSpec::floor().model_id);
    let provider = OnnxMiniLMProvider::load(&model_dir, PlacementUnit::Cpu).expect("the MiniLM provider must load on the CPU");
    assert_eq!(provider.model_id(), MODEL_ID);
    assert_eq!(provider.model_version(), MODEL_VERSION);

    let solo_float = provider.embed_float(PAIR_TEXT).expect("embed_float must succeed");
    assert_eq!(solo_float.len(), MINILM_DIMENSION);
    let solo_engram = provider.embed(PAIR_TEXT).expect("embed must succeed");
    let pair = provider.embed_pair(PAIR_TEXT).expect("embed_pair must succeed");
    assert_eq!(pair, (solo_engram, solo_float), "embed_pair must equal (embed, embed_float)");

    assert_eq!(provider.embed("").expect("empty embed"), Engram::ZERO);
    assert!(provider.embed_float("").expect("empty embed_float").is_empty());
    assert_eq!(provider.embed_pair("").expect("empty embed_pair"), (Engram::ZERO, Vec::new()));

    let fixture = vem_fixture();
    let reference: Vec<f32> = fixture.pooled_f32_bits[0].iter().map(|&bits| f32::from_bits(bits)).collect();
    let actual = provider.embed_float(&fixture.texts[0]).expect("the fixture's first text must embed");
    let c = cosine(&actual, &reference);
    assert!(c >= FIXTURE_COSINE_FLOOR, "fixture text 0: cosine {c:.7} is below {FIXTURE_COSINE_FLOOR}");
    assert_norm_within_reference("fixture text 0", &actual, &reference);

    let mismatched = altered_vocabulary_copy(&model_dir);
    match OnnxMiniLMProvider::load(&mismatched, PlacementUnit::Cpu) {
        Err(EncoderError::TokenizerMismatch { expected, actual }) => {
            assert_eq!(expected, FLOOR_TOKENIZER_HASH);
            assert_ne!(actual, FLOOR_TOKENIZER_HASH);
        }
        Err(other) => panic!("an altered vocab.txt must be TokenizerMismatch, got {other}"),
        Ok(_) => panic!("an altered vocab.txt must not load"),
    }
}
