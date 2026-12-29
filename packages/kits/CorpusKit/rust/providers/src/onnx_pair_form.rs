use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt::Debug;

use corpus_kit::encoder::EncoderError;
use ort::session::SessionInputValue;
use ort::tensor::PrimitiveTensorElementType;
use ort::value::Tensor;

use crate::onnx_input_form::{INPUT_HIGH, INPUT_LOW, INPUT_MID};
use crate::onnx_pair_inference::{pad_pairs, TOKEN_TYPE_IDS};
use crate::onnx_span_inference::{ATTENTION_MASK, INPUT_IDS};
use crate::onnx_tokenizer::PairTokens;
use crate::pad_chunk_planes::pad_chunk_planes;
use crate::shape_ladder::InferenceShape;

const IDS_INPUTS: [&str; 3] = [INPUT_IDS, ATTENTION_MASK, TOKEN_TYPE_IDS];
const THREE_PLANE_INPUTS: [&str; 5] = [INPUT_HIGH, INPUT_MID, INPUT_LOW, ATTENTION_MASK, TOKEN_TYPE_IDS];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnnxPairForm {
    Ids,
    ThreePlane { width: usize },
}

impl OnnxPairForm {
    pub fn from_graph(input_names: &[String], logits: Option<&[i64]>, model_id: &str) -> Result<Self, EncoderError> {
        let declared: BTreeSet<&str> = input_names.iter().map(String::as_str).collect();
        if declared == BTreeSet::from(IDS_INPUTS) {
            return Ok(Self::Ids);
        }
        if declared != BTreeSet::from(THREE_PLANE_INPUTS) {
            return Err(EncoderError::InferenceFailed(format!(
                "{model_id}: the graph declares inputs {input_names:?}, neither {IDS_INPUTS:?} nor {THREE_PLANE_INPUTS:?}"
            )));
        }
        match logits {
            Some(&[_, columns]) if columns >= 1 => usize::try_from(columns)
                .map(|width| Self::ThreePlane { width })
                .map_err(|e| EncoderError::InferenceFailed(format!("{model_id}: logits width {columns}: {e}"))),
            other => Err(EncoderError::InferenceFailed(format!(
                "{model_id}: the three-plane graph declares logits {other:?}, not [rows, columns] with at least one column"
            ))),
        }
    }

    pub fn inputs(self, pairs: &[&PairTokens], shape: InferenceShape, pad_id: u32, model_id: &str)
        -> Result<Vec<(Cow<'static, str>, SessionInputValue<'static>)>, EncoderError> {
        let (ids, mask, types) = pad_pairs(pairs, shape, pad_id);
        match self {
            Self::Ids => Ok(ort::inputs![
                INPUT_IDS => tensor(shape, ids, model_id)?,
                ATTENTION_MASK => tensor(shape, mask, model_id)?,
                TOKEN_TYPE_IDS => tensor(shape, types, model_id)?,
            ]),
            Self::ThreePlane { .. } => {
                let token_lists: Vec<&Vec<u32>> = pairs.iter().map(|pair| &pair.ids).collect();
                let ([high, mid, low], mask) = pad_chunk_planes(&token_lists, shape, pad_id).map_err(|e| {
                    EncoderError::InferenceFailed(format!("{model_id}: a token id outside 0..=8388607 ({e:?})"))
                })?;
                let types: Vec<half::f16> = types.into_iter().map(|t| half::f16::from_f32(t as f32)).collect();
                Ok(ort::inputs![
                    INPUT_HIGH => tensor(shape, high, model_id)?,
                    INPUT_MID => tensor(shape, mid, model_id)?,
                    INPUT_LOW => tensor(shape, low, model_id)?,
                    ATTENTION_MASK => tensor(shape, mask, model_id)?,
                    TOKEN_TYPE_IDS => tensor(shape, types, model_id)?,
                ])
            }
        }
    }

    pub fn logits_shape(self, rows: usize) -> Vec<usize> {
        match self {
            Self::Ids => vec![rows],
            Self::ThreePlane { width } => vec![rows, width],
        }
    }

    pub fn column_zero(self, values: Vec<f32>, rows: usize) -> Vec<f32> {
        match self {
            Self::Ids => values,
            Self::ThreePlane { width } => (0..rows).map(|row| values[row * width]).collect(),
        }
    }
}

fn tensor<T: PrimitiveTensorElementType + Debug + Clone + 'static>(shape: InferenceShape, data: Vec<T>, model_id: &str)
    -> Result<SessionInputValue<'static>, EncoderError> {
    Tensor::from_array(([shape.rows, shape.length], data))
        .map(SessionInputValue::from)
        .map_err(|e| EncoderError::InferenceFailed(format!("{model_id}: {e}")))
}
