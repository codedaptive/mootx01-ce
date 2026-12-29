// codechi:test zit
// bit_field/tests.rs: unit tests of the bit_field primitives.

use super::*;

#[test]
fn extract_field_lsb_6_bits() {
    // Cookbook §2.3 state at bits 0-5.
    assert_eq!(extract_field(0b101010, 0, 6), 0b101010);
    assert_eq!(extract_field(33, 0, 6), 33); // tombstoned
}

#[test]
fn extract_field_middle_field_6_bits() {
    // Cookbook §2.3 trust at bits 18-23. Trust=canonical=3.
    let adj: i64 = 3 << 18;
    assert_eq!(extract_field(adj, 18, 6), 3);
    // Lower bits don't leak into the extraction.
    let adj2: i64 = (3 << 18) | 0x3F;
    assert_eq!(extract_field(adj2, 18, 6), 3);
}

#[test]
fn extract_field_high_bits_dont_pollute() {
    // Cookbook §2.5 enrichment_status at bits 36-41.
    let prov: i64 = 2 << 36;
    assert_eq!(extract_field(prov, 36, 6), 2);
}

#[test]
fn write_field_preserves_other_fields() {
    // Adjective: state=active(0) at bits 0-5, trust=canonical(3) at 18-23.
    let prior: i64 = 3 << 18; // trust=canonical, state=active
    let next = write_field(33, prior, 0, 6); // state -> tombstoned
    assert_eq!(extract_field(next, 0, 6), 33);
    assert_eq!(extract_field(next, 18, 6), 3); // trust preserved
}

#[test]
fn write_field_overwrites_field_cleanly() {
    let prior: i64 = 0x3F << 18; // trust=63 (all bits set in trust field)
    let next = write_field(3, prior, 18, 6); // overwrite with canonical
    assert_eq!(extract_field(next, 18, 6), 3);
}

#[test]
fn write_field_truncates_oversize_value() {
    // value=0x7F (7 bits) into a 6-bit field truncates to 0x3F.
    let next = write_field(0x7F, 0, 0, 6);
    assert_eq!(extract_field(next, 0, 6), 0x3F);
}

#[test]
fn extract_flag_returns_bool() {
    assert_eq!(extract_flag(0, 26), false);
    assert_eq!(extract_flag(1i64 << 26, 26), true);
    // Bit 27 set doesn't bleed into bit 26's read.
    assert_eq!(extract_flag(1i64 << 27, 26), false);
}

#[test]
fn write_flag_preserves_other_bits() {
    let prior: i64 = (1 << 24) | (1 << 25); // state_extension + lineage_clustering
    let next = write_flag(true, prior, 26); // set dreaming_recalc_required
    assert_eq!(extract_flag(next, 24), true);
    assert_eq!(extract_flag(next, 25), true);
    assert_eq!(extract_flag(next, 26), true);
}

#[test]
fn write_flag_can_clear() {
    let prior: i64 = 0xFF;
    let next = write_flag(false, prior, 3);
    assert_eq!(next, 0xF7); // bit 3 cleared
}

#[test]
fn popcount_matches_set_bits() {
    assert_eq!(popcount(0), 0);
    assert_eq!(popcount(1), 1);
    assert_eq!(popcount(0xFF), 8);
    assert_eq!(popcount(-1), 64); // all bits set in two's complement
}

#[test]
fn hamming_distance_symmetric() {
    assert_eq!(hamming_distance(0b1100, 0b0011), 4);
    assert_eq!(hamming_distance(0b0011, 0b1100), 4);
    assert_eq!(hamming_distance(42, 42), 0);
}

#[test]
fn xor_fold_empty_is_zero() {
    let empty: Vec<i64> = vec![];
    assert_eq!(xor_fold(empty), 0);
}

#[test]
fn xor_fold_self_cancels() {
    // a ^ a = 0; pair of identical values cancels.
    assert_eq!(xor_fold(vec![0x1234_5678i64, 0x1234_5678]), 0);
    // a ^ b ^ a = b.
    assert_eq!(xor_fold(vec![0xAA, 0xBB, 0xAA]), 0xBB);
}

#[test]
fn round_trip_cookbook_2_3_layout() {
    // Build cookbook §2.3 layout from scratch: state, sensitivity,
    // exportability, trust, three flags. Round-trip every field.
    let mut adj: i64 = 0;
    adj = write_field(2, adj, 0, 6);   // state=contested
    adj = write_field(16, adj, 6, 6);  // sensitivity=elevated
    adj = write_field(0, adj, 12, 6);  // exportability=private
    adj = write_field(3, adj, 18, 6);  // trust=canonical
    adj = write_flag(true, adj, 24);   // state_extension
    adj = write_flag(false, adj, 25);  // lineage_clustering
    adj = write_flag(true, adj, 26);   // dreaming_recalc_required

    assert_eq!(extract_field(adj, 0, 6), 2);
    assert_eq!(extract_field(adj, 6, 6), 16);
    assert_eq!(extract_field(adj, 12, 6), 0);
    assert_eq!(extract_field(adj, 18, 6), 3);
    assert_eq!(extract_flag(adj, 24), true);
    assert_eq!(extract_flag(adj, 25), false);
    assert_eq!(extract_flag(adj, 26), true);
}
