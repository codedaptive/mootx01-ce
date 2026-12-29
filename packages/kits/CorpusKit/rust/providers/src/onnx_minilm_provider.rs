use std::path::Path;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, PlacementUnit, SpanInference};

use crate::onnx_span_inference::OnnxSpanInference;
use crate::span_encoder_factory::verify_vocabulary;

mod embedding_provider;

#[cfg(test)]
mod tests;

pub struct OnnxMiniLMProvider {
    inference: Box<dyn SpanInference>,
}

impl OnnxMiniLMProvider {
    pub const MODEL_ID: &'static str = "onnx-minilm-l6-v2";
    pub const MODEL_VERSION: &'static str = "MiniLM-L6-v2-r1_l256";
    pub const DIMENSION: usize = 384;
    pub const PROJECTION_SEED: u64 = 0x4F4E_4E58_4D4C_4D31;

    pub fn load(model_dir: &Path, unit: PlacementUnit) -> Result<Self, EncoderError> {
        let spec = EncoderModelSpec::floor();
        verify_vocabulary(model_dir, &spec.tokenizer_hash)?;
        OnnxSpanInference::load(&spec, model_dir, unit).map(|inference| Self::from_inference(Box::new(inference)))
    }

    pub(crate) fn from_inference(inference: Box<dyn SpanInference>) -> Self {
        Self { inference }
    }
}
