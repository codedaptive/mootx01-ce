use std::borrow::Cow;
use std::fmt::Debug;

use corpus_kit::encoder::EncoderError;
use ort::session::SessionInputValue;
use ort::tensor::PrimitiveTensorElementType;
use ort::value::Tensor;

use crate::onnx_span_inference::{pad_chunk, ATTENTION_MASK, INPUT_IDS};
use crate::pad_chunk_planes::pad_chunk_planes;
use crate::shape_ladder::InferenceShape;

pub const INPUT_HIGH: &str = "input_high";
pub const INPUT_MID: &str = "input_mid";
pub const INPUT_LOW: &str = "input_low";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnnxInputForm {
    Ids,
    ThreePlane,
}

impl OnnxInputForm {
    pub fn from_input_names(names: &[String], model_id: &str) -> Result<Self, EncoderError> {
        let declares = |wanted: &&str| names.iter().any(|name| name == wanted);
        if declares(&INPUT_IDS) {
            return Ok(Self::Ids);
        }
        if [INPUT_HIGH, INPUT_MID, INPUT_LOW].iter().all(declares) {
            return Ok(Self::ThreePlane);
        }
        Err(EncoderError::LoadFailed(format!(
            "{model_id}: the graph declares inputs {names:?}, neither {INPUT_IDS} nor {INPUT_HIGH}, {INPUT_MID} and {INPUT_LOW}"
        )))
    }

    pub fn inputs(self, token_lists: &[&Vec<u32>], shape: InferenceShape, pad_id: u32, model_id: &str)
        -> Result<Vec<(Cow<'static, str>, SessionInputValue<'static>)>, EncoderError> {
        match self {
            Self::Ids => {
                let (ids, mask) = pad_chunk(token_lists, shape, pad_id);
                Ok(ort::inputs![
                    INPUT_IDS => tensor(shape, ids, model_id)?,
                    ATTENTION_MASK => tensor(shape, mask, model_id)?,
                ])
            }
            Self::ThreePlane => {
                let ([high, mid, low], mask) = pad_chunk_planes(token_lists, shape, pad_id).map_err(|e| {
                    EncoderError::InferenceFailed(format!("{model_id}: a token id outside 0..=8388607 ({e:?})"))
                })?;
                Ok(ort::inputs![
                    INPUT_HIGH => tensor(shape, high, model_id)?,
                    INPUT_MID => tensor(shape, mid, model_id)?,
                    INPUT_LOW => tensor(shape, low, model_id)?,
                    ATTENTION_MASK => tensor(shape, mask, model_id)?,
                ])
            }
        }
    }
}

fn tensor<T: PrimitiveTensorElementType + Debug + Clone + 'static>(shape: InferenceShape, data: Vec<T>, model_id: &str)
    -> Result<SessionInputValue<'static>, EncoderError> {
    Tensor::from_array(([shape.rows, shape.length], data))
        .map(SessionInputValue::from)
        .map_err(|e| EncoderError::InferenceFailed(format!("{model_id}: {e}")))
}
