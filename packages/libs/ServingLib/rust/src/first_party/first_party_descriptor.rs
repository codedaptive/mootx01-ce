#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstPartyDescriptor {
    pub schema_version: i64,
    pub provider_identifier: String,
    pub service_identifier: String,
    pub endpoint: String,
    pub auth_protocol: String,
    pub auth_key_identifier: String,
    pub published_at: u64,
    pub instance_identifier: [u8; 16],
    pub estate_identifier: [u8; 16],
    pub binary_version: String,
    pub contract_revision: i64,
    pub mcp_protocol_version: String,
    pub capabilities: Vec<String>,
    pub credential_generation: u64,
    pub descriptor_generation: u64,
    pub descriptor_mac: Vec<u8>,
}
