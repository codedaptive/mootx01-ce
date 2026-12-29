use crate::drawer::Drawer;

// --- FNV-1a helpers (owned by SubstrateTypes; see substrate_types::fnv tests) ---
//
// The pure-FNV-1a determinism tests live in SubstrateTypes; here we
// keep only the tests that pin DrawerFingerprint's specific use of
// it (udc_prefix_hash, estate_uuid_byte).

mod capture_week_bucket_tests;
mod estate_fingerprint_families_tests;
mod fingerprint_field_sensitivity_tests;
mod qid_closure_fingerprint_tests;
mod udc_prefix_hash_tests;

// Hex letters in both, so a test reads the uppercase hash text a store passes
// (`uuid_text`).
pub(super) const UUID_A: &str = "1A2B3C4D-1111-4111-A111-11111111111A";
pub(super) const UUID_B: &str = "2B3C4D5E-2222-4222-B222-22222222222B";

pub(super) fn sample(udc: &str) -> Drawer {
    let mut d = Drawer::new(
        "d1",
        "hello",
        "test-parent",
        "alice",
        1_700_000_000,
        "test-v1",
    );
    d.udc_code = udc.to_string();
    d
}
