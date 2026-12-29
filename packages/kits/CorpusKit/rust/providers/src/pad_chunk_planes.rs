use model_runtime_kit::{RuntimeFailure, TokenIdSplit};

use crate::onnx_span_inference::pad_chunk;
use crate::shape_ladder::InferenceShape;

pub fn pad_chunk_planes(token_lists: &[&Vec<u32>], shape: InferenceShape, pad_id: u32)
    -> Result<([Vec<half::f16>; 3], Vec<half::f16>), RuntimeFailure> {
    let (ids, mask) = pad_chunk(token_lists, shape, pad_id);
    let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
    let planes: [Vec<u16>; 3] = TokenIdSplit::Base64.digits(&ids)?.try_into().map_err(|_| RuntimeFailure::InferenceFailed)?;
    Ok((planes.map(|plane| plane.into_iter().map(|digit| half::f16::from_f32(f32::from(digit))).collect()), mask))
}
