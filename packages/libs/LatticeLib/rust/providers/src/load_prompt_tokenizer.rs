use std::path::Path;

use model_runtime_kit::RuntimeFailure;
use tokenizers::Tokenizer;

/// A tokenizer loaded from a GLiClass `tokenizer.json` with truncation and
/// padding off, as the runtime uses it.
pub fn load_prompt_tokenizer(path: &Path) -> Result<Tokenizer, RuntimeFailure> {
    let mut tokenizer = Tokenizer::from_file(path).map_err(|_| RuntimeFailure::AssetMismatch)?;
    tokenizer
        .with_truncation(None)
        .map_err(|_| RuntimeFailure::AssetMismatch)?;
    tokenizer.with_padding(None);
    Ok(tokenizer)
}
