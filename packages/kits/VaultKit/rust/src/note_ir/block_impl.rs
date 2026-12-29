use super::block::Block;

impl Block {
    /// Construct a `Block` with an explicit kind. See `Block::markdown` for
    /// the common case.
    pub fn new(kind: impl Into<String>, text: impl Into<String>) -> Self {
        Self { kind: kind.into(), text: text.into() }
    }

    /// Convenience: a plain `"markdown"` block.
    pub fn markdown(text: impl Into<String>) -> Self {
        Self::new("markdown", text)
    }
}
