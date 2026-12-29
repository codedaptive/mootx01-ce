use super::canonical_encoder::CanonicalEncoder;
use super::first_party_auth_protocol::FirstPartyAuthProtocol;
use super::first_party_descriptor::FirstPartyDescriptor;
use super::provider_version_vector::ProviderVersionVector;
use crate::ServingProfile;

impl ProviderVersionVector {
    pub fn schema3_mac(
        descriptor: &FirstPartyDescriptor,
        vector: &Self,
        installation_root: &[u8],
        profile: &ServingProfile,
    ) -> Vec<u8> {
        let mut encoder = CanonicalEncoder::new();
        encoder.append_bytes(&descriptor.mac_input(profile));
        vector.append_wire1_fields(&mut encoder);
        substrate_kernel::hkdf::hmac(
            &FirstPartyAuthProtocol::descriptor_key(installation_root, profile),
            encoder.bytes(),
        )
        .to_vec()
    }

    pub fn verify_schema3_mac(
        descriptor: &FirstPartyDescriptor,
        vector: &Self,
        installation_root: &[u8],
        profile: &ServingProfile,
    ) -> bool {
        if !descriptor.has_encodable_field_widths()
            || descriptor.descriptor_mac.len() != FirstPartyAuthProtocol::MAC_BYTE_COUNT
            || !vector.has_encodable_field_widths()
        {
            return false;
        }
        FirstPartyAuthProtocol::constant_time_equals(
            &Self::schema3_mac(descriptor, vector, installation_root, profile),
            &descriptor.descriptor_mac,
        )
    }
}
