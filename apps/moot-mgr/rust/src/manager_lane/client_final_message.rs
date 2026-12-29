//! What `client_final` computes: the message to send and the signature the daemon must
//! answer with.

use super::scram_constants::KEY_BYTE_COUNT;

/// The client-final message and the expected server signature.
pub(crate) struct ClientFinalMessage {
    /// "c=biws,r=<nonce>,p=<proof>".
    pub(crate) message: String,
    /// HMAC(ServerKey, AuthMessage): the `v=` value `verify_server_final` expects.
    pub(crate) server_signature: [u8; KEY_BYTE_COUNT],
}
