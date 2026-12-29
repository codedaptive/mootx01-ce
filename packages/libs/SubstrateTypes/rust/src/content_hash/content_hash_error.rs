/// Errors for ContentHash construction from external input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentHashError {
    /// Input was not 64 bytes long; carries the actual length.
    InvalidHexLength(usize),
    /// Input contained a non-hex or non-ASCII character.
    InvalidHexCharacter,
}
