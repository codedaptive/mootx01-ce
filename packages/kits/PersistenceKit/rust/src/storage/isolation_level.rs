//! `IsolationLevel`: the isolation a `Storage::transaction` asks for.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationLevel {
    ReadCommitted,
    RepeatableRead,
    Serializable,
}
