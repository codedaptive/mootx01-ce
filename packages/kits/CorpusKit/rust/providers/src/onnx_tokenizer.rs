//! The BERT WordPiece tokenizer the ONNX seams run over the model
//! directory's `vocab.txt`.
//!
//! The ONNX asset ships with the vocabulary alone (the manifest covers
//! `vocab.txt` and the graph directory), so the tokenizer is built from it
//! here with the `tokenizers` crate's BERT pieces rather than read from a
//! `tokenizer.json`: clean control characters, lowercase and strip accents
//! (both pinned vocabularies are uncased), isolate CJK ideographs and
//! punctuation, greedy longest-match WordPiece with the `##` continuation
//! prefix and `[UNK]` for a piece the vocabulary lacks, then `[CLS] … [SEP]`
//! for one text and `[CLS] q … [SEP] s … [SEP]` with segment ids 0 / 1 for a
//! pair, truncated longest-first so the whole sequence is at most
//! `max_tokens` (the special tokens counted). No padding here: the seams pad
//! a chunk onto its planned shape.

use std::path::Path;

use tokenizers::models::wordpiece::WordPiece;
use tokenizers::normalizers::BertNormalizer;
use tokenizers::pre_tokenizers::bert::BertPreTokenizer;
use tokenizers::processors::bert::BertProcessing;
use tokenizers::{Model, Tokenizer, TruncationDirection, TruncationParams, TruncationStrategy};

/// The ids of one tokenised pair, in sequence order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairTokens {
    /// `[CLS] q… [SEP] s… [SEP]`.
    pub ids: Vec<u32>,
    /// `0` for `[CLS] q… [SEP]`, `1` for `s… [SEP]`.
    pub type_ids: Vec<u32>,
}

/// A WordPiece tokenizer over one vocabulary.
pub struct OnnxTokenizer {
    tokenizer: Tokenizer,
    pad_id: u32,
    max_tokens: usize,
}

impl OnnxTokenizer {
    /// Build the tokenizer from `vocab_path`, truncating every sequence to
    /// `max_tokens` ids (the profile's `max_sequence`).
    pub fn from_vocabulary(vocab_path: &Path, max_tokens: usize) -> Result<Self, String> {
        let vocab = vocab_path.to_str().ok_or_else(|| format!("{}: not a UTF-8 path", vocab_path.display()))?;
        let model = WordPiece::from_file(vocab)
            .unk_token("[UNK]".to_string())
            .continuing_subword_prefix("##".to_string())
            .build()
            .map_err(|e| format!("{}: {e}", vocab_path.display()))?;
        let id = |token: &str| -> Result<u32, String> {
            model.token_to_id(token).ok_or_else(|| format!("{}: vocabulary lacks {token}", vocab_path.display()))
        };
        let (cls, sep, pad) = (id("[CLS]")?, id("[SEP]")?, id("[PAD]")?);
        let mut tokenizer = Tokenizer::new(model);
        // clean_text, handle_chinese_chars, strip_accents (None: follows
        // lowercase), lowercase: the `bert-base-uncased` recipe both pinned
        // vocabularies were built for.
        tokenizer.with_normalizer(Some(BertNormalizer::new(true, true, None, true)));
        tokenizer.with_pre_tokenizer(Some(BertPreTokenizer));
        tokenizer.with_post_processor(Some(BertProcessing::new(("[SEP]".to_string(), sep), ("[CLS]".to_string(), cls))));
        tokenizer
            .with_truncation(Some(TruncationParams {
                max_length: max_tokens.max(3),
                strategy: TruncationStrategy::LongestFirst,
                stride: 0,
                direction: TruncationDirection::Right,
            }))
            .map_err(|e| format!("configuring truncation: {e}"))?;
        tokenizer.with_padding(None);
        Ok(Self { tokenizer, pad_id: pad, max_tokens: max_tokens.max(3) })
    }

    /// The `[PAD]` id the seams fill a chunk's unused positions with.
    pub fn pad_id(&self) -> u32 {
        self.pad_id
    }

    /// The longest sequence `encode` and `encode_pair` return.
    pub fn max_tokens(&self) -> usize {
        self.max_tokens
    }

    /// `[CLS]` + word pieces + `[SEP]`, at most `max_tokens` ids.
    pub fn encode(&self, text: &str) -> Result<Vec<u32>, String> {
        let encoding = self.tokenizer.encode(text, true).map_err(|e| format!("tokenizing: {e}"))?;
        Ok(encoding.get_ids().to_vec())
    }

    /// The pair form with segment ids, truncated longest-first.
    pub fn encode_pair(&self, query: &str, span: &str) -> Result<PairTokens, String> {
        let encoding = self.tokenizer.encode((query, span), true).map_err(|e| format!("tokenizing pair: {e}"))?;
        Ok(PairTokens { ids: encoding.get_ids().to_vec(), type_ids: encoding.get_type_ids().to_vec() })
    }
}
