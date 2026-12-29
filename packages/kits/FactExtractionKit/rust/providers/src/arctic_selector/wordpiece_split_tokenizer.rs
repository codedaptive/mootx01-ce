//! The span split's tokenizer, built from a BERT `vocab.txt`.
use std::path::Path;
use tokenizers::Tokenizer;

/// The tokenizer the span split counts with, built from a BERT `vocab.txt`
/// (id = line index) exactly as Swift `WordPieceTokenizer` reads it: BERT
/// uncased normalization (clean text, CJK spacing, accent stripping,
/// lowercasing), BERT pre-tokenization, WordPiece with `##` continuations and
/// `[UNK]`, 100 characters per word. No added tokens and no post-processor, so
/// literal `[CLS]` / `[SEP]` text is ordinary text and `encode(_, false)`
/// counts content pieces only.
pub(crate) fn wordpiece_split_tokenizer(vocab: &Path) -> Result<Tokenizer, String> {
    use tokenizers::{
        models::wordpiece::WordPiece, normalizers::bert::BertNormalizer,
        pre_tokenizers::bert::BertPreTokenizer,
    };
    let model = WordPiece::from_file(vocab.to_str().ok_or("vocab path is not UTF-8")?)
        .unk_token("[UNK]".into())
        .continuing_subword_prefix("##".into())
        .max_input_chars_per_word(100)
        .build()
        .map_err(|e| e.to_string())?;
    let mut tokenizer = Tokenizer::new(model);
    tokenizer.with_normalizer(Some(BertNormalizer::new(true, true, Some(true), true)));
    tokenizer.with_pre_tokenizer(Some(BertPreTokenizer));
    Ok(tokenizer)
}
