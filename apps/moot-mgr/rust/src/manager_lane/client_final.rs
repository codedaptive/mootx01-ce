//! The SCRAM client-final message and the expected server signature (RFC 5802 §3).

use base64::{engine::general_purpose::STANDARD, Engine};

use super::client_final_message::ClientFinalMessage;
use super::hmac_sha256::hmac_sha256;
use super::manager_lane_keys::ManagerLaneKeys;
use super::scram_constants::CHANNEL_BINDING;
use super::server_first::ServerFirst;

/// AuthMessage = client-first-bare,server-first,client-final-without-proof;
/// proof = ClientKey XOR HMAC(StoredKey, AuthMessage); the server signature is
/// HMAC(ServerKey, AuthMessage).
pub(crate) fn client_final(keys: &ManagerLaneKeys, client_first_bare: &str, server_first: &ServerFirst) -> ClientFinalMessage {
    let without_proof = format!("c={CHANNEL_BINDING},r={}", server_first.nonce);
    let auth_message = format!("{client_first_bare},{},{without_proof}", server_first.raw);
    let mut proof = hmac_sha256(&keys.stored_key, auth_message.as_bytes());
    proof.iter_mut().zip(keys.client_key).for_each(|(byte, key)| *byte ^= key);
    ClientFinalMessage {
        message: format!("{without_proof},p={}", STANDARD.encode(proof)),
        server_signature: hmac_sha256(&keys.server_key, auth_message.as_bytes()),
    }
}
