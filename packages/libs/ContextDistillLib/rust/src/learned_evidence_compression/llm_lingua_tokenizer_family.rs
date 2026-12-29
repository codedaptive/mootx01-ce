//! `LLMLinguaTokenizerFamily`: WordPiece or SentencePiece.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LLMLinguaTokenizerFamily { WordPiece, SentencePiece }
