// codechi:test zut
use super::contract_identity::*;

#[test]
fn provider_contract_identity_matches_swift() {
    assert_eq!(*PROVIDER_NAME, "FirstPartyProvider");
    assert_eq!(*CONTRACT_VERSION, "1.3.0");
    assert_eq!(*PREVIOUS_CONTRACT_VERSION, "1.2.0");
    assert_eq!(*PREVIOUS_CAPABILITY_DIGEST, "7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06");
    assert_eq!(*PRIOR_CONTRACT_VERSION, "1.1.0");
    assert_eq!(*PRIOR_CAPABILITY_DIGEST, "3cb6f168d86fc2c1dc0f5384f1ac5972c8c16d49ff08b32a862abaaab2d3a77e");
    assert_eq!(*LEGACY_CONTRACT_VERSION, "1.0.0");
    assert_eq!(*LEGACY_CAPABILITY_DIGEST, "88d682d7dd74754040b9a6ae5c81c9ddabcb830ee1fc0d0891e573edbebbfde7");
    assert_eq!(*SUPPORTED_ARIA_VERSION, "v2");
}
