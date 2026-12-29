use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use tokenizers::{Model, Tokenizer};

#[derive(Deserialize)]
pub(super) struct TokenizerFile {
    added_tokens: Vec<AddedToken>,
    normalizer: Value,
    pre_tokenizer: Value,
    post_processor: Option<PostProcessor>,
    model: BpeModel,
}

#[derive(Deserialize)]
struct AddedToken {
    id: u32,
    content: String,
}

#[derive(Deserialize)]
struct PostProcessor {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    single: Vec<Piece>,
    #[serde(default)]
    special_tokens: HashMap<String, SpecialToken>,
}

#[derive(Deserialize)]
enum Piece {
    SpecialToken { id: String },
    Sequence {},
}

#[derive(Deserialize)]
struct SpecialToken {
    ids: Vec<u32>,
}

#[derive(Deserialize)]
struct BpeModel {
    #[serde(rename = "type")]
    kind: String,
    dropout: Option<f32>,
    unk_token: Option<String>,
    continuing_subword_prefix: Option<String>,
    end_of_word_suffix: Option<String>,
    #[serde(default)]
    fuse_unk: bool,
    #[serde(default)]
    byte_fallback: bool,
}

impl TokenizerFile {
    pub(super) fn read(tokenizer: &Tokenizer) -> Option<Self> {
        serde_json::from_str(&tokenizer.to_string(false).ok()?).ok()
    }

    pub(super) fn has_prompt_shape(&self, tokenizer: &Tokenizer) -> bool {
        self.model.kind == "BPE" && (self.is_byte_level() || self.is_metaspace(tokenizer))
    }

    fn is_byte_level(&self) -> bool {
        self.pre_tokenizer["type"] == "ByteLevel" && (self.normalizer.is_null() || self.normalizer == json!({"type": "NFC"}))
    }

    fn is_metaspace(&self, tokenizer: &Tokenizer) -> bool {
        let model = &self.model;
        self.normalizer == json!({"type": "Replace", "pattern": {"String": " "}, "content": "▁"})
            && self.pre_tokenizer == json!({"type": "Metaspace", "replacement": "▁", "prepend_scheme": "always", "split": true})
            && model.byte_fallback
            && model.fuse_unk
            && model.unk_token.as_ref().is_some_and(|unk| tokenizer.get_model().token_to_id(unk).is_some())
            && model.dropout.is_none()
            && model.continuing_subword_prefix.is_none()
            && model.end_of_word_suffix.is_none()
    }

    pub(super) fn added_token(&self, contents: &[&str]) -> Option<u32> {
        let mut ids = self.added_tokens.iter().filter(|token| contents.contains(&token.content.as_str())).map(|token| token.id);
        let id = ids.next()?;
        ids.next().is_none().then_some(id)
    }

    pub(super) fn boundaries(&self) -> Option<((String, u32), (String, u32))> {
        let processor = self.post_processor.as_ref().filter(|processor| processor.kind == "TemplateProcessing")?;
        let [Piece::SpecialToken { id: open }, Piece::Sequence {}, Piece::SpecialToken { id: close }] = processor.single.as_slice() else {
            return None;
        };
        let id = |token: &String| match processor.special_tokens.get(token)?.ids.as_slice() {
            [id] => Some(*id),
            _ => None,
        };
        Some(((open.clone(), id(open)?), (close.clone(), id(close)?)))
    }
}
