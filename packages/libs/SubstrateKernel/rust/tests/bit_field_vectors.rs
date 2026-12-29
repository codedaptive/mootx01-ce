// codechi:test zit
use substrate_kernel::bit_field;

#[test]
fn masked_equals() {
    assert!(bit_field::masked_equals(3, 0xF, 3));
    assert!(bit_field::masked_equals(0x13, 0xF, 3));
    assert!(!bit_field::masked_equals(2, 0xF, 3));
    assert!(!bit_field::masked_equals(0xFF, 0xF, 0x1F));
}
