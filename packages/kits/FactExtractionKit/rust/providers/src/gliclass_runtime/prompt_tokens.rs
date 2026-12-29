use super::tokenizer_file::TokenizerFile;
use super::RESERVED_MARKERS;
use model_runtime_kit::RuntimeFailure;
use tokenizers::Tokenizer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptTokens {
    pub open: u32,
    pub close: u32,
    pub label: u32,
    pub separator: u32,
    pub pad: u32,
    pub open_token: String,
    pub close_token: String,
}

impl PromptTokens {
    pub fn read(tokenizer: &Tokenizer) -> Result<Self, RuntimeFailure> {
        let file = TokenizerFile::read(tokenizer)
            .filter(|file| file.has_prompt_shape(tokenizer))
            .ok_or(RuntimeFailure::AssetMismatch)?;
        let ((open_token, open), (close_token, close)) = file.boundaries().ok_or(RuntimeFailure::AssetMismatch)?;
        Ok(Self {
            open,
            close,
            label: file.added_token(&["<<LABEL>>"]).ok_or(RuntimeFailure::AssetMismatch)?,
            separator: file.added_token(&["<<SEP>>"]).ok_or(RuntimeFailure::AssetMismatch)?,
            pad: file.added_token(&["[PAD]", "<pad>"]).ok_or(RuntimeFailure::AssetMismatch)?,
            open_token,
            close_token,
        })
    }

    pub fn reserved_markers(&self) -> Vec<String> {
        let mut markers: Vec<String> = RESERVED_MARKERS.iter().map(|marker| marker.to_string()).collect();
        for token in [&self.open_token, &self.close_token] {
            if !markers.contains(token) {
                markers.push(token.clone());
            }
        }
        markers
    }
}
