use std::path::Path;

use corpus_kit::encoder::EncoderError;

use super::{SpanEncoderFactory, VOCABULARY_FILE_NAME};

pub(crate) fn verify_vocabulary(model_dir: &Path, expected_hash: &str) -> Result<(), EncoderError> {
    let vocab_path = model_dir.join(VOCABULARY_FILE_NAME);
    let vocab = std::fs::read(&vocab_path)
        .map_err(|e| EncoderError::ModelUnavailable(format!("{}: {e}", vocab_path.display())))?;
    let actual = SpanEncoderFactory::hex_digest(&vocab);
    if actual != expected_hash {
        return Err(EncoderError::TokenizerMismatch { expected: expected_hash.to_string(), actual });
    }
    Ok(())
}
