// codechi:test rit
use std::collections::BTreeMap;

use serving_lib::{CanonicalEncoder, FirstPartyAuthProtocol, ProviderVersionVector};

use super::support::profile::mootx01_profile;
use super::support::{fixed_root, vector_descriptor, ESTATE_UUID, INSTANCE_UUID};

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

#[test]
fn descriptor_key_derivation() {
    let derived = FirstPartyAuthProtocol::descriptor_key(&fixed_root(), &mootx01_profile());
    let expected =
        substrate_kernel::hkdf::derive_key_with_byte_salt(&fixed_root(), &[0u8; 32], b"MOOTX01-DESCRIPTOR-v1", 32);
    assert_eq!(derived, expected);
    assert_eq!(derived.len(), 32);
}

#[test]
fn descriptor_mac_input_excludes_the_mac() {
    let profile = mootx01_profile();
    let without_mac = vector_descriptor(vec![]).mac_input(&profile);
    assert_eq!(without_mac, vector_descriptor(vec![0xFF; 32]).mac_input(&profile));
    let mut domain = CanonicalEncoder::new();
    domain.append_string("MOOTX01-DESCRIPTOR-v1");
    assert!(without_mac.starts_with(domain.bytes()));
}

#[test]
fn descriptor_mac_detects_mutation() {
    let profile = mootx01_profile();
    let key = FirstPartyAuthProtocol::descriptor_key(&fixed_root(), &profile);
    let base = vector_descriptor(vec![]);
    let base_mac = substrate_kernel::hkdf::hmac(&key, &base.mac_input(&profile));
    let mut regenerated = base.clone();
    regenerated.credential_generation = 2;
    let mut reendpointed = base.clone();
    reendpointed.endpoint = "http://127.0.0.1:4243/mcp/first-party".into();
    for (name, mutated) in [("credentialGeneration", regenerated), ("endpoint", reendpointed)] {
        assert_ne!(substrate_kernel::hkdf::hmac(&key, &mutated.mac_input(&profile)), base_mac, "{name}");
    }
}

#[test]
fn descriptor_digest_includes_the_mac() {
    let profile = mootx01_profile();
    let signed = vector_descriptor(vec![0x11; 32]).digest(&profile);
    let forged = vector_descriptor(vec![0x22; 32]).digest(&profile);
    assert_ne!(signed, forged);
    assert_eq!(signed.len(), 32);
}

#[test]
fn negative_version_fields_are_unencodable() {
    let mut negative_schema = vector_descriptor(vec![]);
    negative_schema.schema_version = -1;
    let mut negative_revision = vector_descriptor(vec![]);
    negative_revision.contract_revision = -1;
    for (name, descriptor, encodable) in [
        ("negative schema", negative_schema, false),
        ("negative revision", negative_revision, false),
        ("vector descriptor", vector_descriptor(vec![]), true),
    ] {
        assert_eq!(descriptor.has_encodable_field_widths(), encodable, "{name}");
    }
}

#[test]
fn negative_version_fields_do_not_trap() {
    let profile = mootx01_profile();
    let mut descriptor = vector_descriptor(vec![]);
    descriptor.schema_version = i64::MIN;
    descriptor.contract_revision = -1;
    let bytes = descriptor.mac_input(&profile);
    assert_eq!(bytes[25..33], [0x80, 0, 0, 0, 0, 0, 0, 0]);
    assert!(contains(&bytes, &[0xFF; 8]));
    assert_eq!(descriptor.digest(&profile).len(), 32);
    assert!(!descriptor.verify_mac(&fixed_root(), &profile));

    let transcript = FirstPartyAuthProtocol::session_transcript(
        &[0; 32], "p", "s", "e", INSTANCE_UUID, ESTATE_UUID, "1.0.0", i64::MIN, -1, "v", 0, 0, &[],
        &[], &[], 0, 0, 0, &profile,
    );
    assert!(contains(&transcript, &[0x80, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]));
}

#[test]
fn schema_two_verify_mac_refuses_schema_three_seal() {
    let profile = mootx01_profile();
    let root = fixed_root();
    let mut schema_two = vector_descriptor(vec![]);
    schema_two.descriptor_mac = substrate_kernel::hkdf::hmac(
        &FirstPartyAuthProtocol::descriptor_key(&root, &profile),
        &schema_two.mac_input(&profile),
    )
    .to_vec();
    assert!(schema_two.verify_mac(&root, &profile));

    let current = ProviderVersionVector {
        provider_release_generation: 1,
        management_revision_minimum: 1,
        management_revision_maximum: 1,
        data_plane_revision_minimum: 2,
        data_plane_revision_maximum: 2,
        estate_schema_minimum: 1,
        estate_schema_maximum: 1,
        migration_target_schema: None,
        capability_revisions: BTreeMap::new(),
    };
    let mut schema_three = vector_descriptor(vec![]);
    schema_three.schema_version = 3;
    schema_three.descriptor_mac = ProviderVersionVector::schema3_mac(&schema_three, &current, &root, &profile);
    assert!(ProviderVersionVector::verify_schema3_mac(&schema_three, &current, &root, &profile));
    assert!(!schema_three.verify_mac(&root, &profile));
}

#[test]
fn schema3_mac_input_contains_version3() {
    let mut descriptor = vector_descriptor(vec![]);
    descriptor.schema_version = FirstPartyAuthProtocol::DESCRIPTOR_SCHEMA_VERSION;
    assert!(contains(&descriptor.mac_input(&mootx01_profile()), &[0, 0, 0, 0, 0, 0, 0, 3]));
}

#[test]
fn schema2_mac_input_has_version2_not_version3() {
    let descriptor = vector_descriptor(vec![]);
    assert_eq!(descriptor.schema_version, 2);
    let input = descriptor.mac_input(&mootx01_profile());
    assert!(!contains(&input, &[0, 0, 0, 0, 0, 0, 0, 3]));
    assert!(contains(&input, &[0, 0, 0, 0, 0, 0, 0, 2]));
}
