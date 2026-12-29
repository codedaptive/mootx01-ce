//! The fixed shapes an encoder asset carries and the plan that cuts a batch
//! into chunks of those shapes (RUST_ONNX_ENCODER_SPEC Part 2). Same inputs
//! give the same chunks in both ports.
//!
//! An ONNX asset carries one fixed-shape graph per shape,
//! `<artifact>-r<rows>_l<length>.onnx`, over one shared weights file, as the
//! Core AI asset carries one entrypoint per shape; a runtime that compiles a
//! program per distinct input shape (Core ML on Apple hardware, like Core AI)
//! then compiles exactly these. The product ships six shapes per encoder:
//! 1×32 and 1×64 for queries, 64×128 for the span drain's chunks, 16×128
//! and 16×256 for rerank batches, 1×512 for anything longer one input at a
//! time. The set is read from the asset's file names, never from a constant
//! here, so a different export changes the shapes without a code change.
//!
//! The pick rule (the spec's table): a chunk runs on the smallest shape that
//! holds it, shortest length first and fewest rows within that length, so a
//! lone input of 65 to 128 tokens takes 16×128 and 1×512 is kept for inputs
//! above 256. Cutting walks the inputs in token-count order and closes the
//! open chunk when the next, longer, input needs a shape that cannot carry
//! the chunk's row count.

mod chunk;
mod construction;
mod inference_shape;
mod plan;
mod queries;

pub use chunk::Chunk;
pub use inference_shape::InferenceShape;

/// The shapes one asset carries, and the plan that cuts a batch into chunks
/// of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeLadder {
    /// Shortest first, fewest rows first within a length, each once: the
    /// order the pick rule reads them in.
    shapes: Vec<InferenceShape>,
}

#[cfg(test)]
mod tests;
