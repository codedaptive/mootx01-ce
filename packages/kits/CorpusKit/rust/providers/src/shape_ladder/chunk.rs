//! `Chunk`: one planned chunk of a batch.

use super::InferenceShape;

/// One planned chunk: the indices of the inputs it carries, in token-count
/// order, and the shape it runs on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub indices: Vec<usize>,
    pub shape: InferenceShape,
}
