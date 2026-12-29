/// Errors from fingerprint wire decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fingerprint256Error {
    /// Input length was not 32 bytes; carries the actual length.
    InvalidWireLength(usize),
}
