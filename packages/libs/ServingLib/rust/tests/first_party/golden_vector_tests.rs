// codechi:test rit
use serde_json::Value;
use serving_lib::{FirstPartyAuthProtocol as P, FirstPartyDescriptor};

use super::support::golden::{bytes_field, golden_descriptor, load_golden, string_field, u64_field};
use super::support::profile::mootx01_profile;
use super::support::{encode_hex, fixed_root, vector_descriptor};

fn transcript_for(descriptor: &FirstPartyDescriptor, session: &Value, digest: &[u8]) -> Vec<u8> {
    P::session_transcript(
        digest,
        &descriptor.provider_identifier,
        &descriptor.service_identifier,
        &descriptor.endpoint,
        descriptor.instance_identifier,
        descriptor.estate_identifier,
        &descriptor.binary_version,
        descriptor.schema_version,
        descriptor.contract_revision,
        &descriptor.mcp_protocol_version,
        descriptor.credential_generation,
        descriptor.descriptor_generation,
        &bytes_field(session, "clientNonceHex"),
        &bytes_field(session, "serverNonceHex"),
        &bytes_field(session, "sessionIdentifierHex"),
        u64_field(session, "issuedAt"),
        u64_field(session, "idleExpiry"),
        u64_field(session, "absoluteExpiry"),
        &mootx01_profile(),
    )
}

#[test]
fn golden_vectors_match_implementation() {
    let vectors = load_golden();
    assert_eq!(u64_field(&vectors, "vectorVersion"), 1);
    assert_eq!(string_field(&vectors, "authProtocol"), P::AUTH_PROTOCOL_IDENTIFIER);
    assert_eq!(bytes_field(&vectors, "installationRootHex"), fixed_root());
    let descriptor = &vectors["descriptor"];
    let mac = bytes_field(descriptor, "descriptorMACHex");
    assert_eq!(golden_descriptor(descriptor, mac.clone()), vector_descriptor(mac));
}

#[test]
fn descriptor_vectors_reproduce() {
    let profile = mootx01_profile();
    let vectors = load_golden();
    let fields = &vectors["descriptor"];
    let root = bytes_field(&vectors, "installationRootHex");
    let key = P::descriptor_key(&root, &profile);
    assert_eq!(encode_hex(&key), string_field(fields, "descriptorKeyHex"));
    let mut descriptor = golden_descriptor(fields, vec![]);
    let mac_input = descriptor.mac_input(&profile);
    assert_eq!(encode_hex(&mac_input), string_field(fields, "macInputHex"));
    descriptor.descriptor_mac = substrate_kernel::hkdf::hmac(&key, &mac_input).to_vec();
    assert_eq!(encode_hex(&descriptor.descriptor_mac), string_field(fields, "descriptorMACHex"));
    assert_eq!(encode_hex(&descriptor.canonical_bytes(&profile)), string_field(fields, "canonicalBytesHex"));
    assert_eq!(encode_hex(&descriptor.digest(&profile)), string_field(fields, "digestHex"));
    assert!(descriptor.verify_mac(&root, &profile));
}

#[test]
fn session_vectors_reproduce() {
    let profile = mootx01_profile();
    let vectors = load_golden();
    let root = bytes_field(&vectors, "installationRootHex");
    let session = &vectors["session"];
    let digest = bytes_field(&vectors["descriptor"], "digestHex");
    let transcript = transcript_for(&golden_descriptor(&vectors["descriptor"], vec![]), session, &digest);
    let auth_key = P::auth_key(&root, &digest, &profile);
    let session_key = P::session_key(&root, &transcript, &profile);
    let session_id = bytes_field(session, "sessionIdentifierHex");
    let rows: [(&str, Vec<u8>); 7] = [
        ("transcriptHex", transcript.clone()),
        ("transcriptDigestHex", substrate_kernel::sha256::hash(&transcript).to_vec()),
        ("authKeyHex", auth_key.clone()),
        ("sessionKeyHex", session_key.clone()),
        ("serverProofHex", P::server_proof(&auth_key, &transcript, &profile)),
        ("clientProofHex", P::client_proof(&auth_key, &transcript, &profile)),
        ("establishmentProofHex", P::establishment_proof(&session_key, &transcript, &profile)),
    ];
    for (key, actual) in rows {
        assert_eq!(encode_hex(&actual), string_field(session, key), "{key}");
    }
    let id_header = P::base64url_encode(&session_id);
    assert_eq!(id_header, string_field(session, "sessionIdentifierBase64URL"));
    assert_eq!(P::base64url_decode(&id_header), Some(session_id));
    assert_eq!(
        format!("{} {id_header}", profile.authorization_scheme),
        string_field(session, "authorizationHeaderValue")
    );
}

#[test]
fn request_mac_vectors_reproduce() {
    let profile = mootx01_profile();
    let vectors = load_golden();
    let session = &vectors["session"];
    let (key, id) = (bytes_field(session, "sessionKeyHex"), bytes_field(session, "sessionIdentifierHex"));
    let requests = vectors["requests"].as_array().expect("requests");
    assert_eq!(requests.len(), 5);
    for request in requests {
        let sequence = u64_field(request, "sequence");
        let body = string_field(request, "bodyUTF8").as_bytes();
        assert_eq!(encode_hex(&substrate_kernel::sha256::hash(body)), string_field(request, "bodySHA256Hex"));
        let mac = P::request_mac(
            &key, &id, sequence, P::REQUEST_METHOD, &profile.request_path, P::CONTENT_TYPE, body, &profile,
        );
        assert_eq!(encode_hex(&mac), string_field(request, "macHex"), "sequence {sequence}");
        assert_eq!(P::base64url_encode(&mac), string_field(request, "macBase64URL"));
        let header = string_field(request, "sequenceHeader");
        assert_eq!(P::format_sequence_header(sequence), header);
        assert_eq!(P::parse_sequence_header(header), Some(sequence));
    }
}

#[test]
fn response_mac_vectors_reproduce() {
    let profile = mootx01_profile();
    let vectors = load_golden();
    let session = &vectors["session"];
    let (key, id) = (bytes_field(session, "sessionKeyHex"), bytes_field(session, "sessionIdentifierHex"));
    let responses = vectors["responses"].as_array().expect("responses");
    let statuses: Vec<u64> = responses.iter().map(|r| u64_field(r, "status")).collect();
    assert_eq!(statuses, vec![200, 204, 401]);
    for response in responses {
        let sequence = u64_field(response, "sequence");
        let status = u16::try_from(u64_field(response, "status")).expect("status");
        let content_type = string_field(response, "contentType");
        let body = string_field(response, "bodyUTF8").as_bytes();
        let mac = P::response_mac(&key, &id, sequence, status, content_type, body, &profile);
        assert_eq!(encode_hex(&mac), string_field(response, "macHex"), "status {status}");
        assert_eq!(P::base64url_encode(&mac), string_field(response, "macBase64URL"));
    }
}

#[test]
fn negative_vectors_reproduce() {
    let profile = mootx01_profile();
    let vectors = load_golden();
    let (fields, session, negative) = (&vectors["descriptor"], &vectors["session"], &vectors["negative"]);
    let root = bytes_field(&vectors, "installationRootHex");
    let mut flipped_mac = bytes_field(fields, "descriptorMACHex");
    flipped_mac[0] ^= 0x01;
    let flipped_digest = golden_descriptor(fields, flipped_mac).digest(&profile);
    assert_ne!(encode_hex(&flipped_digest), string_field(fields, "digestHex"));

    let digest = bytes_field(fields, "digestHex");
    let mut transcript = transcript_for(&golden_descriptor(fields, vec![]), session, &digest);
    transcript[0] ^= 0x01;
    let auth_key = P::auth_key(&root, &digest, &profile);

    let (key, id) = (bytes_field(session, "sessionKeyHex"), bytes_field(session, "sessionIdentifierHex"));
    let mut body = br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.to_vec();
    body[0] ^= 0x01;
    let ok_body = br#"{"jsonrpc":"2.0","id":1,"result":{}}"#;
    let mutated_status = P::response_mac(&key, &id, 1, 401, P::CONTENT_TYPE, ok_body, &profile);
    assert_ne!(encode_hex(&mutated_status), string_field(&vectors["responses"][0], "macHex"));
    let rows: [(&str, Vec<u8>); 4] = [
        ("descriptorMACBit0FlippedDigestHex", flipped_digest),
        ("transcriptBit0FlippedServerProofHex", P::server_proof(&auth_key, &transcript, &profile)),
        (
            "requestBodyBit0FlippedMACHex",
            P::request_mac(&key, &id, 1, P::REQUEST_METHOD, &profile.request_path, P::CONTENT_TYPE, &body, &profile),
        ),
        ("responseStatusMutated401MACHex", mutated_status),
    ];
    for (name, actual) in rows {
        assert_eq!(encode_hex(&actual), string_field(negative, name), "{name}");
    }
}
