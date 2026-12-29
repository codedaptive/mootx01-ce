#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OnnxTinyGeometry {
    pub(super) prefill_tokens: usize,
    pub(super) maximum_tokens: usize,
    pub(super) layers: usize,
    pub(super) key_value_heads: usize,
    pub(super) head_dimension: usize,
}

impl OnnxTinyGeometry {
    pub(super) fn cache_shape(&self) -> [usize; 5] {
        [self.layers, 1, self.key_value_heads, self.maximum_tokens, self.head_dimension]
    }
}
