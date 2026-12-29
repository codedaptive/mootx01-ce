// codechi:test rit
use serving_lib::FirstPartyAuthProtocol as P;

use super::support::profile::mootx01_profile;
use super::support::{fixed_root, sample_transcript, vector_descriptor};

const KEY: [u8; 32] = [0x5A; 32];
const SESSION: [u8; 16] = [0x07; 16];
const PING: &[u8] = br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
const OK: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{}}"#;

fn sample_auth_key() -> Vec<u8> {
    let profile = mootx01_profile();
    P::auth_key(&fixed_root(), &vector_descriptor(vec![0x11; 32]).digest(&profile), &profile)
}

#[test]
fn proofs_are_domain_separated() {
    let profile = mootx01_profile();
    let transcript = sample_transcript();
    let server = P::server_proof(&sample_auth_key(), &transcript, &profile);
    let client = P::client_proof(&sample_auth_key(), &transcript, &profile);
    assert_ne!(server, client);
    assert_eq!(server.len(), 32);
    assert_eq!(client.len(), 32);
}

#[test]
fn session_key_derivation() {
    let transcript = sample_transcript();
    let session_key = P::session_key(&fixed_root(), &transcript, &mootx01_profile());
    let expected = substrate_kernel::hkdf::derive_key_with_byte_salt(&fixed_root(), &substrate_kernel::sha256::hash(&transcript), b"MOOTX01-REQUEST-SESSION-v1", 32);
    assert_eq!(session_key, expected);
    assert_ne!(session_key, sample_auth_key());
}

#[test]
fn establishment_proof_uses_session_key() {
    let profile = mootx01_profile();
    let transcript = sample_transcript();
    let session_key = P::session_key(&fixed_root(), &transcript, &profile);
    assert_ne!(
        P::establishment_proof(&session_key, &transcript, &profile),
        P::establishment_proof(&sample_auth_key(), &transcript, &profile)
    );
}

#[test]
fn request_mac_field_coverage() {
    let profile = mootx01_profile();
    let mac = |session: &[u8], sequence: u64, method: &str, path: &str, content_type: &str, body: &[u8]| {
        P::request_mac(&KEY, session, sequence, method, path, content_type, body, &profile)
    };
    let base = mac(&SESSION, 1, "POST", "/mcp/first-party", "application/json", PING);
    let other_body = br#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
    let rows: [(&str, Vec<u8>); 6] = [
        ("sequence", mac(&SESSION, 2, "POST", "/mcp/first-party", "application/json", PING)),
        ("method", mac(&SESSION, 1, "PUT", "/mcp/first-party", "application/json", PING)),
        ("path", mac(&SESSION, 1, "POST", "/mcp/first-party/session/challenge", "application/json", PING)),
        ("content type", mac(&SESSION, 1, "POST", "/mcp/first-party", "text/plain", PING)),
        ("body", mac(&SESSION, 1, "POST", "/mcp/first-party", "application/json", other_body)),
        ("session", mac(&[0x08; 16], 1, "POST", "/mcp/first-party", "application/json", PING)),
    ];
    for (name, mutated) in rows {
        assert_ne!(mutated, base, "{name}");
    }
}

#[test]
fn response_mac_field_coverage() {
    let profile = mootx01_profile();
    let mac = |sequence: u64, status: u16, content_type: &str, body: &[u8]| {
        P::response_mac(&KEY, &SESSION, sequence, status, content_type, body, &profile)
    };
    let base = mac(1, 200, "application/json", OK);
    let rows: [(&str, Vec<u8>); 4] = [
        ("status", mac(1, 401, "application/json", OK)),
        ("sequence", mac(2, 200, "application/json", OK)),
        ("content type", mac(1, 200, "", OK)),
        ("body", mac(1, 200, "application/json", b"")),
    ];
    for (name, mutated) in rows {
        assert_ne!(mutated, base, "{name}");
    }
}

#[test]
fn request_and_response_are_domain_separated() {
    let profile = mootx01_profile();
    let request = P::request_mac(&KEY, &SESSION, 1, "POST", "/mcp/first-party", "application/json", b"", &profile);
    let response = P::response_mac(&KEY, &SESSION, 1, 200, "application/json", b"", &profile);
    assert_ne!(request, response);
}
