// codechi:test zut
use super::ManagerLaneAdmission;

#[test]
fn listener_admits_sixteen_and_refuses_seventeenth() {
    let admission = ManagerLaneAdmission::new(16);
    for _ in 0..16 { assert!(admission.admit()); }
    assert!(!admission.admit());
}

#[test]
fn releasing_one_slot_admits_exactly_one() {
    let admission = ManagerLaneAdmission::new(16);
    for _ in 0..16 { assert!(admission.admit()); }
    admission.release();
    assert!(admission.admit());
    assert!(!admission.admit());
}

#[test]
fn releasing_all_admitted_slots_restores_capacity() {
    let admission = ManagerLaneAdmission::new(16);
    for _ in 0..16 { assert!(admission.admit()); }
    for _ in 0..16 { admission.release(); }
    for _ in 0..16 { assert!(admission.admit()); }
    assert!(!admission.admit());
}
