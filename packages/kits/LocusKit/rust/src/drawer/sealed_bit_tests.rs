// codechi:test rit
use substrate_kernel::bit_field;

#[test]
fn bit_27_set_means_sealed() {
    let adj = bit_field::write_flag(true, 0, 27);
    assert!(bit_field::extract_flag(adj, 27));
}

#[test]
fn bit_27_clear_means_unsealed() {
    assert!(!bit_field::extract_flag(0, 27));
}

#[test]
fn sealed_independent_of_trust() {
    let adj = bit_field::write_field(3, 0, 18, 6); // canonical
    assert!(
        !bit_field::extract_flag(adj, 27),
        "trust set must not set seal"
    );
    let sealed = bit_field::write_flag(true, adj, 27);
    assert!(bit_field::extract_flag(sealed, 27));
    assert_eq!((sealed >> 18) & 0x3F, 3, "sealing must not disturb trust");
}

#[test]
fn bit_27_does_not_collide_with_bit_26() {
    let only_seal = bit_field::write_flag(true, 0, 27);
    assert!(
        !bit_field::extract_flag(only_seal, 26),
        "27 must not read as 26"
    );
}
