use super::canonical_encoder::CanonicalEncoder;
use super::first_party_auth_protocol::FirstPartyAuthProtocol;
use super::first_party_descriptor::FirstPartyDescriptor;
use crate::ServingProfile;

impl FirstPartyDescriptor {
    pub fn mac_input(&self, profile: &ServingProfile) -> Vec<u8> {
        let mut encoder = CanonicalEncoder::new();
        encoder.append_string(&profile.descriptor_domain);
        encoder.append_u64(u64::from_be_bytes(self.schema_version.to_be_bytes()));
        encoder.append_string(&self.provider_identifier);
        encoder.append_string(&self.service_identifier);
        encoder.append_string(&self.endpoint);
        encoder.append_string(&self.auth_protocol);
        encoder.append_string(&self.auth_key_identifier);
        encoder.append_u64(self.published_at);
        encoder.append_uuid(self.instance_identifier);
        encoder.append_uuid(self.estate_identifier);
        encoder.append_string(&self.binary_version);
        encoder.append_u64(u64::from_be_bytes(self.contract_revision.to_be_bytes()));
        encoder.append_string(&self.mcp_protocol_version);
        encoder.append_capabilities(&self.capabilities);
        encoder.append_u64(self.credential_generation);
        encoder.append_u64(self.descriptor_generation);
        encoder.into_bytes()
    }

    pub fn canonical_bytes(&self, profile: &ServingProfile) -> Vec<u8> {
        let mut encoder = CanonicalEncoder::new();
        encoder.append_bytes(&self.mac_input(profile));
        encoder.append_bytes(&self.descriptor_mac);
        encoder.into_bytes()
    }

    pub fn digest(&self, profile: &ServingProfile) -> Vec<u8> {
        substrate_kernel::sha256::hash(&self.canonical_bytes(profile)).to_vec()
    }

    pub fn has_encodable_field_widths(&self) -> bool {
        self.schema_version >= 0
            && self.contract_revision >= 0
            && u32::try_from(self.descriptor_mac.len()).is_ok()
            && u32::try_from(self.capabilities.len()).is_ok()
    }

    pub fn verify_mac(&self, installation_root: &[u8], profile: &ServingProfile) -> bool {
        if !self.has_encodable_field_widths()
            || self.descriptor_mac.len() != FirstPartyAuthProtocol::MAC_BYTE_COUNT
        {
            return false;
        }
        let expected = substrate_kernel::hkdf::hmac(
            &FirstPartyAuthProtocol::descriptor_key(installation_root, profile),
            &self.mac_input(profile),
        );
        FirstPartyAuthProtocol::constant_time_equals(&expected, &self.descriptor_mac)
    }
}
