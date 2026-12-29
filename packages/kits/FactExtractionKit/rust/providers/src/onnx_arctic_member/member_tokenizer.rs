use super::INVALID_MEMBER;
use crate::arctic_selector::WordPieceIds;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;
use tokenizers::Tokenizer;

const XLM_R_SPECIALS: [&str; 5] = ["<s>", "<pad>", "</s>", "<unk>", "<mask>"];

pub(super) enum MemberTokenizer {
    WordPiece(WordPieceIds),
    XlmR { tokenizer: Tokenizer, pad: u32 },
}

impl MemberTokenizer {
    pub(super) fn load(directory: &Path) -> Result<Self, String> {
        let vocab = directory.join("vocab.txt");
        let json = directory.join("tokenizer.json");
        match (vocab.is_file(), json.is_file()) {
            (true, false) => WordPieceIds::load(&vocab).map(Self::WordPiece).map_err(|_| INVALID_MEMBER.to_string()),
            (false, true) => Self::xlm_r(&json),
            _ => Err(INVALID_MEMBER.into()),
        }
    }

    fn xlm_r(json: &Path) -> Result<Self, String> {
        model_runtime_kit::check_xlm_tokenizer_pin(json).map_err(|_| INVALID_MEMBER.to_string())?;
        let mut tokenizer = Tokenizer::from_file(json).map_err(|_| INVALID_MEMBER.to_string())?;
        tokenizer.with_truncation(None).map_err(|_| INVALID_MEMBER.to_string())?;
        tokenizer.with_padding(None);
        tokenizer.set_encode_special_tokens(true);
        let pad = tokenizer.token_to_id("<pad>").ok_or_else(|| INVALID_MEMBER.to_string())?;
        Ok(Self::XlmR { tokenizer, pad })
    }

    pub(super) fn ids(&self, text: &str) -> Result<Vec<u32>, RuntimeFailure> {
        match self {
            Self::WordPiece(ids) => ids.ids(text),
            Self::XlmR { tokenizer, .. } => {
                if XLM_R_SPECIALS.iter().any(|special| text.contains(special)) {
                    return Err(RuntimeFailure::ReservedMarker);
                }
                Ok(tokenizer.encode(text, true).map_err(|_| RuntimeFailure::InferenceFailed)?.get_ids().to_vec())
            }
        }
    }

    pub(super) fn pad_id(&self) -> u32 {
        match self {
            Self::WordPiece(ids) => ids.pad_id(),
            Self::XlmR { pad, .. } => *pad,
        }
    }
}

#[cfg(test)]
#[path = "member_tokenizer_tests.rs"]
mod tests;
