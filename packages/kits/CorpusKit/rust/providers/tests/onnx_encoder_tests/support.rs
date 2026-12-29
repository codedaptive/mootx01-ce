//! Shared helpers for the ONNX Runtime encoder seam tests.

use std::path::{Path, PathBuf};

use corpus_kit::encoder::{EncoderModelSpec, Pooling};
use corpus_kit_providers::{EncoderModelSeed, InferenceShape};

use crate::scratch;
use scratch::ScratchDir;

pub(super) fn shape(rows: usize, length: usize) -> InferenceShape {
    InferenceShape { rows, length }
}

/// A fresh scratch directory, removed when the returned guard drops.
pub(super) fn scratch(tag: &str) -> ScratchDir {
    ScratchDir::new(&format!("onnx-encoder-tests-{tag}"))
}

/// A vocabulary with the four special tokens and a few words, one per line
/// as `vocab.txt` is.
pub(super) fn write_small_vocab(dir: &Path) -> PathBuf {
    let path = dir.join("vocab.txt");
    let words = ["[PAD]", "[UNK]", "[CLS]", "[SEP]", "the", "api", "time", "##out", "is", "30", "seconds", "paris", "capital", "of", "france", "what"];
    std::fs::write(&path, words.join("\n") + "\n").unwrap();
    path
}

pub(super) fn arctic_spec() -> EncoderModelSpec {
    EncoderModelSpec {
        model_id: EncoderModelSeed::MODEL_ID.to_string(),
        model_version: EncoderModelSeed::MODEL_VERSION.to_string(),
        dim: EncoderModelSeed::DIM,
        query_prefix: EncoderModelSeed::QUERY_PREFIX.to_string(),
        doc_prefix: EncoderModelSeed::DOC_PREFIX.to_string(),
        pooling: Pooling::Cls,
        tokenizer_hash: EncoderModelSeed::TOKENIZER_HASH.to_string(),
        window_words: EncoderModelSeed::WINDOW_WORDS,
        overlap_divisor: EncoderModelSeed::OVERLAP_DIVISOR,
        max_spans: EncoderModelSeed::MAX_SPANS,
        max_sequence: EncoderModelSeed::MAX_SEQUENCE,
    }
}

/// The model directory under `MOOT_ONNX_ENCODER_ASSETS`, when the assets and
/// the runtime are present.
pub(super) fn asset_dir(model_id: &str) -> Option<PathBuf> {
    let root = std::env::var_os("MOOT_ONNX_ENCODER_ASSETS")?;
    std::env::var_os("ORT_DYLIB_PATH")?;
    let dir = PathBuf::from(root).join(model_id);
    dir.is_dir().then_some(dir)
}

#[path = "../support/cosine.rs"]
mod cosine;
pub(super) use cosine::cosine;
