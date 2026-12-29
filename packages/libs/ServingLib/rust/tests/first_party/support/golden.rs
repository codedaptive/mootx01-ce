use std::path::PathBuf;

use serde_json::Value;
use serving_lib::FirstPartyDescriptor;

use super::decode_hex;

fn parse_uuid(value: &str) -> [u8; 16] {
    let hex: String = value.chars().filter(|c| *c != '-').collect();
    decode_hex(&hex).try_into().expect("UUID is 16 bytes")
}

pub(in crate::first_party) fn load_golden() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/ARIA_MCP_FIRST_PARTY_AUTH_V1.json");
    serde_json::from_slice(&std::fs::read(path).expect("golden vectors readable"))
        .expect("golden vectors are JSON")
}

pub(in crate::first_party) fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_else(|| panic!("missing string field {key}"))
}

pub(in crate::first_party) fn u64_field(value: &Value, key: &str) -> u64 {
    value[key].as_u64().unwrap_or_else(|| panic!("missing u64 field {key}"))
}

pub(in crate::first_party) fn bytes_field(value: &Value, key: &str) -> Vec<u8> {
    decode_hex(string_field(value, key))
}

pub(in crate::first_party) fn golden_descriptor(descriptor: &Value, mac: Vec<u8>) -> FirstPartyDescriptor {
    FirstPartyDescriptor {
        schema_version: descriptor["schemaVersion"].as_i64().expect("schemaVersion"),
        provider_identifier: string_field(descriptor, "providerIdentifier").into(),
        service_identifier: string_field(descriptor, "serviceIdentifier").into(),
        endpoint: string_field(descriptor, "endpoint").into(),
        auth_protocol: string_field(descriptor, "authProtocol").into(),
        auth_key_identifier: string_field(descriptor, "authKeyIdentifier").into(),
        published_at: u64_field(descriptor, "publishedAt"),
        instance_identifier: parse_uuid(string_field(descriptor, "instanceIdentifier")),
        estate_identifier: parse_uuid(string_field(descriptor, "estateIdentifier")),
        binary_version: string_field(descriptor, "binaryVersion").into(),
        contract_revision: descriptor["contractRevision"].as_i64().expect("contractRevision"),
        mcp_protocol_version: string_field(descriptor, "mcpProtocolVersion").into(),
        capabilities: descriptor["capabilities"]
            .as_array()
            .expect("capabilities")
            .iter()
            .map(|c| c.as_str().expect("capability").to_string())
            .collect(),
        credential_generation: u64_field(descriptor, "credentialGeneration"),
        descriptor_generation: u64_field(descriptor, "descriptorGeneration"),
        descriptor_mac: mac,
    }
}
