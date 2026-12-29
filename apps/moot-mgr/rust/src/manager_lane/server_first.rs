//! The server-first message's attributes (RFC 5802 §5.1), as `parse_server_first` reads them.

/// The parsed server-first message.
#[derive(Debug, PartialEq)]
pub(crate) struct ServerFirst {
    /// The message as received: it is part of the AuthMessage.
    pub(crate) raw: String,
    /// The combined nonce: the client's nonce followed by the server's part.
    pub(crate) nonce: String,
    pub(crate) salt: Vec<u8>,
    /// Any positive count Swift's 64-bit `Int` reads, so a count past u32 reaches
    /// `check_policy` and is refused there as `WeakVerifier`, as in Swift.
    pub(crate) iterations: u64,
}
