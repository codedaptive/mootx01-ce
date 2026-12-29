#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServingProfile {
    pub descriptor_domain: String,
    pub session_domain: String,
    pub auth_domain: String,
    pub server_proof_domain: String,
    pub client_proof_domain: String,
    pub session_key_domain: String,
    pub established_domain: String,
    pub request_domain: String,
    pub response_domain: String,
    pub authorization_scheme: String,
    pub sequence_header_wire_name: String,
    pub request_mac_header_wire_name: String,
    pub response_mac_header_wire_name: String,
    pub keychain_service: String,
    pub keychain_account: String,
    pub auth_key_identifier: String,
    pub provider_identifier: String,
    pub service_identifier: String,
    pub endpoint: String,
    pub request_path: String,
    pub challenge_path: String,
    pub establish_path: String,
    pub restrict_recall_to_exportable_method: String,
    pub hosted_estates_method: String,
    pub open_manager_setup_window_method: String,
    pub product_name: String,
    pub daemon_start_command: String,
}

impl ServingProfile {
    pub fn sequence_header(&self) -> String {
        self.sequence_header_wire_name.to_ascii_lowercase()
    }

    pub fn request_mac_header(&self) -> String {
        self.request_mac_header_wire_name.to_ascii_lowercase()
    }

    pub fn response_mac_header(&self) -> String {
        self.response_mac_header_wire_name.to_ascii_lowercase()
    }
}
