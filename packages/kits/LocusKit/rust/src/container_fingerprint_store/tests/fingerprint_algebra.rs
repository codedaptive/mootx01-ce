// codechi:test zit
use super::*;

#[test]
fn merging_ors_three_fields_and_ands_operational_and() {
    let a = ContainerFingerprint::new_with_and(0b0001, 0b1111, 0b0100, 0b1110);
    let b = ContainerFingerprint::new_with_and(0b1000, 0b1001, 0b1000, 0b1011);
    let m = a.merging(b);
    assert_eq!(m.adjective, 0b1001);
    assert_eq!(m.operational, 0b1111);
    assert_eq!(m.provenance, 0b1100);
    // AND: 0b1110 & 0b1011 = 0b1010
    assert_eq!(m.operational_and, 0b1010);
}

#[test]
fn zero_is_identity_for_merge() {
    let a = ContainerFingerprint::new_with_and(0xFF, 0xAB, 0x42, 0x7F);
    let merged_with_zero = a.merging(ContainerFingerprint::ZERO);
    // OR side: a | ZERO = a (since ZERO.operational = 0, OR with 0 = a)
    assert_eq!(merged_with_zero.adjective, a.adjective);
    assert_eq!(merged_with_zero.operational, a.operational);
    assert_eq!(merged_with_zero.provenance, a.provenance);
    // AND side: a.operational_and & ZERO.operational_and = a.operational_and & -1 = a.operational_and
    assert_eq!(merged_with_zero.operational_and, a.operational_and);

    let zero_merged_with_a = ContainerFingerprint::ZERO.merging(a);
    assert_eq!(zero_merged_with_a.adjective, a.adjective);
    assert_eq!(zero_merged_with_a.operational, a.operational);
    assert_eq!(zero_merged_with_a.provenance, a.provenance);
    assert_eq!(zero_merged_with_a.operational_and, a.operational_and);
}
