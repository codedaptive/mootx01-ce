/// Pooling strategy an encoder applies over its token states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pooling {
    /// Mean over the token states (all-MiniLM-L6-v2, bge-small).
    Mean,
    /// The [CLS] token state.
    Cls,
}
