use super::tokenizer_shape::checked_shape;
use crate::cross_encoder_judge_text::PAIR_SPECIALS;
use fact_extraction_kit::FactExtractionError;
use serde_json::Value;
use std::path::Path;
use tokenizers::Tokenizer;

fn invalid(reason: &str) -> FactExtractionError {
    FactExtractionError::InvalidRequest(reason.into())
}

const TOKENIZER_INVALID: &str = "cross-encoder judge tokenizer is invalid";
/// The package's tokenizer, as the lab's `tok(text, add_special_tokens=False)`.
pub struct CrossEncoderTokenizer {
    tokenizer: Tokenizer,
    cls: u32,
    sep: u32,
    pub(super) pad: u32,
}

impl CrossEncoderTokenizer {
    /// Reads `tokenizer.json`, refused (`InvalidRequest`, "cross-encoder judge
    /// tokenizer is invalid") unless it is exactly the lab packages' shape:
    /// - `model`: `Unigram`, `byte_fallback` false, `unk_id` an index into
    ///   `vocab`, `vocab` a list of `[piece, score]` with a non-empty piece
    ///   and a finite score;
    /// - `normalizer`: exactly `Sequence[Replace(\s{2,}|[\n\r\t] -> " "), NFC,
    ///   Strip(right)]`, and `pre_tokenizer` exactly `Metaspace("▁", always,
    ///   split)`, bare or as a one-item `Sequence` (whole-object comparisons:
    ///   no other key is allowed);
    /// - `post_processor`: `TemplateProcessing` whose `pair` is
    ///   `[CLS] A [SEP] B [SEP]` (the `type_id`s are not compared: the model
    ///   has no token types), with `[CLS]` and `[SEP]` each one id in 0..=i32::MAX in its
    ///   `special_tokens`;
    /// - every `added_tokens` entry is `special` true and `normalized`,
    ///   `lstrip`, `rstrip` and `single_word` false, with a non-empty
    ///   content and an id in 0..=Int32 max, no id and no content used twice
    ///   (checked on the file, before the crate's parse keeps one of a
    ///   repeat); they hold `[PAD]`, whose id pads the feed;
    /// - no vocabulary or added-token id outside Int32, and no two vocabulary
    ///   pieces sharing an id.
    ///
    /// The file's own truncation and padding are cleared.
    pub fn load(path: &Path) -> Result<Self, FactExtractionError> {
        let bytes = std::fs::read(path).map_err(|_| invalid(TOKENIZER_INVALID))?;
        let file: Value = serde_json::from_slice(&bytes).map_err(|_| invalid(TOKENIZER_INVALID))?;
        let (cls, sep, pad) = checked_shape(&file).ok_or_else(|| invalid(TOKENIZER_INVALID))?;
        let mut tokenizer = Tokenizer::from_bytes(&bytes).map_err(|_| invalid(TOKENIZER_INVALID))?;
        tokenizer.with_truncation(None).map_err(|_| invalid(TOKENIZER_INVALID))?;
        tokenizer.with_padding(None);
        let vocab = tokenizer.get_vocab(false);
        let ids: std::collections::BTreeSet<u32> = vocab.values().copied().collect();
        if ids.len() != vocab.len() || ids.iter().chain(tokenizer.get_added_tokens_decoder().keys()).any(|&id| id > i32::MAX as u32) {
            return Err(invalid(TOKENIZER_INVALID));
        }
        Ok(Self { tokenizer, cls, sep, pad })
    }

    /// The text's ids without specials. The shape check leaves the Unigram a
    /// valid `unk_id`, whose absence is its only encoding error, so none is
    /// expected; one would give no ids.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        self.tokenizer.encode(text, false).map(|e| e.get_ids().to_vec()).unwrap_or_default()
    }

    /// `[CLS] premise [SEP] claim [SEP]` with only the premise cut from the
    /// right to fit `max_tokens`, as `tok(premise, claim, truncation='only_first',
    /// max_length=max_tokens)`.
    pub fn pair_ids(&self, premise: &str, claim: &str, max_tokens: usize) -> Vec<u32> {
        self.pair_of(self.encode(premise), &self.encode(claim), max_tokens)
    }

    pub(super) fn pair_of(&self, mut premise: Vec<u32>, claim: &[u32], max_tokens: usize) -> Vec<u32> {
        premise.truncate(max_tokens.saturating_sub(claim.len() + PAIR_SPECIALS));
        let mut ids = Vec::with_capacity(premise.len() + claim.len() + PAIR_SPECIALS);
        ids.push(self.cls);
        ids.extend(premise);
        ids.push(self.sep);
        ids.extend_from_slice(claim);
        ids.push(self.sep);
        ids
    }
}
