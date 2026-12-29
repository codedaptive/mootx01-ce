#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BridgeEnd {
    EndOfInput,
    ReadError(String),
}
