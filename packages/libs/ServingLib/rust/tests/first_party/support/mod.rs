use serving_lib::{FirstPartyAuthProtocol, FirstPartyDescriptor};

use profile::mootx01_profile;

pub(super) mod golden;
pub(crate) mod profile;
pub(super) mod provider_examples;

pub(super) fn fixed_root() -> Vec<u8> {
    (0u8..32).collect()
}

pub(super) const INSTANCE_UUID: [u8; 16] = [
    0x3F, 0x25, 0x04, 0xE0, 0x4F, 0x89, 0x11, 0xD3, 0x9A, 0x0C, 0x03, 0x05, 0xE8, 0x2C, 0x33, 0x01,
];

pub(super) const ESTATE_UUID: [u8; 16] = [
    0x0A, 0x5B, 0x9C, 0x3D, 0x7E, 0x21, 0x4F, 0x6A, 0x8B, 0x4C, 0x1D, 0x2E, 0x3F, 0x4A, 0x5B, 0x6C,
];

pub(super) fn vector_descriptor(mac: Vec<u8>) -> FirstPartyDescriptor {
    FirstPartyDescriptor {
        schema_version: 2,
        provider_identifier: "com.mootx01.mgr".into(),
        service_identifier: "com.mootx01.daemon".into(),
        endpoint: "http://127.0.0.1:4242/mcp/first-party".into(),
        auth_protocol: "hmac-sha256-hkdf-v1".into(),
        auth_key_identifier: "installation-root-v1".into(),
        published_at: 1_766_000_000,
        instance_identifier: INSTANCE_UUID,
        estate_identifier: ESTATE_UUID,
        binary_version: "1.1.0".into(),
        contract_revision: 2,
        mcp_protocol_version: "2025-11-25".into(),
        capabilities: vec![
            "authenticated-first-party".into(),
            "resident-estate".into(),
            "tool-surface".into(),
        ],
        credential_generation: 1,
        descriptor_generation: 1,
        descriptor_mac: mac,
    }
}

pub(super) fn sample_transcript() -> Vec<u8> {
    let profile = mootx01_profile();
    let d = vector_descriptor(vec![0x11; 32]);
    FirstPartyAuthProtocol::session_transcript(
        &d.digest(&profile),
        &d.provider_identifier,
        &d.service_identifier,
        &d.endpoint,
        d.instance_identifier,
        d.estate_identifier,
        &d.binary_version,
        d.schema_version,
        d.contract_revision,
        &d.mcp_protocol_version,
        d.credential_generation,
        d.descriptor_generation,
        &[0xC1; 32],
        &[0x53; 32],
        &[0x07; 16],
        1_766_000_100,
        1_766_000_100 + 900,
        1_766_000_100 + 28_800,
        &profile,
    )
}

pub(super) fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn decode_hex(value: &str) -> Vec<u8> {
    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).expect("valid hex"))
        .collect()
}
