use super::wordpiece_split_tokenizer;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;
use tokenizers::Tokenizer;

pub(crate) struct WordPieceIds {
    tokenizer: Tokenizer,
    cls: u32,
    sep: u32,
    pad: u32,
}

impl WordPieceIds {
    pub(crate) fn load(vocab: &Path) -> Result<Self, String> {
        let tokenizer = wordpiece_split_tokenizer(vocab)?;
        let id = |token: &str| tokenizer.token_to_id(token).ok_or_else(|| format!("vocab missing {token}"));
        let (cls, sep, pad) = (id("[CLS]")?, id("[SEP]")?, id("[PAD]")?);
        Ok(Self { tokenizer, cls, sep, pad })
    }

    pub(crate) fn ids(&self, text: &str) -> Result<Vec<u32>, RuntimeFailure> {
        let content = self.tokenizer.encode(text, false).map_err(|_| RuntimeFailure::InferenceFailed)?;
        Ok([self.cls].into_iter().chain(content.get_ids().iter().copied()).chain([self.sep]).collect())
    }

    pub(crate) fn pad_id(&self) -> u32 {
        self.pad
    }

    pub(crate) fn tokenizer(&self) -> &Tokenizer {
        &self.tokenizer
    }
}

#[cfg(test)]
#[path = "word_piece_ids_tests.rs"]
mod tests;
