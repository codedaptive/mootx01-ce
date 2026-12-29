//! The shape ladder's unit tests, by the symbol they test; their shared
//! imports and the product ladder they run on.

use corpus_kit::encoder::EncoderError;

use super::*;

/// The product's six shapes, as an asset lists them, in no particular order.
const PRODUCT_NAMES: [&str; 6] = ["r16_l128", "r1_l512", "r1_l32", "r64_l128", "r16_l256", "r1_l64"];

fn product() -> ShapeLadder {
    ShapeLadder::from_entrypoint_names(PRODUCT_NAMES).unwrap()
}

fn shape(rows: usize, length: usize) -> InferenceShape {
    InferenceShape { rows, length }
}

mod inference_shape;
mod shape_ladder;
