use crate::gliclass_runtime::{load_prompt_tokenizer, PromptTokens};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn check_gliclass_member_boundaries(member: &Path, label_texts: &BTreeMap<String, String>) -> Result<(), String> {
    let tokens = load_prompt_tokenizer(&member.join("tokenizer.json"))
        .and_then(|tokenizer| PromptTokens::read(&tokenizer))
        .map_err(|_| "invalid GLiClass finder member".to_string())?;
    if label_texts.values().any(|text| text.contains(&tokens.open_token) || text.contains(&tokens.close_token)) {
        return Err("invalid finder labels".into());
    }
    Ok(())
}
