//! The GLiClass prompt's token ids.
use super::inference_failure;
use model_runtime_kit::RuntimeFailure;
use tokenizers::Tokenizer;

/// The prompt `<<LABEL>>t1…<<LABEL>>tN<<SEP>>text` encoded with specials, and
/// its special-token mask, as HF `encode(prompt, add_special_tokens=True)`.
pub fn prompt_ids<S: AsRef<str>>(
    tokenizer: &Tokenizer,
    labels: &[S],
    text: &str,
) -> Result<(Vec<u32>, Vec<u32>), RuntimeFailure> {
    let prompt = labels
        .iter()
        .map(|label| format!("<<LABEL>>{}", label.as_ref()))
        .collect::<String>()
        + "<<SEP>>"
        + text;
    let encoded = tokenizer.encode(prompt, true).map_err(inference_failure)?;
    Ok((encoded.get_ids().to_vec(), encoded.get_special_tokens_mask().to_vec()))
}
