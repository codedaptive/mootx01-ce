use super::first_party_auth_protocol::FirstPartyAuthProtocol;

impl FirstPartyAuthProtocol {
    pub const AUTH_PROTOCOL_IDENTIFIER: &'static str = "hmac-sha256-hkdf-v1";

    pub const DESCRIPTOR_SCHEMA_VERSION: i64 = 3;

    pub const CONTRACT_REVISION: i64 = 2;

    pub const MCP_PROTOCOL_VERSION: &'static str = "2025-11-25";

    pub const ROOT_KEY_BYTE_COUNT: usize = 32;
}
