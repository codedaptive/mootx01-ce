// codechi:test zut
use super::*;

#[test]
fn equal_bytes() {
    assert!(constant_time_equal(&[0, 42, 255], &[0, 42, 255]));
}

#[test]
fn unequal_bytes() {
    assert!(!constant_time_equal(&[0, 42, 255], &[1, 42, 255]));
    assert!(!constant_time_equal(&[0, 42, 255], &[0, 42, 254]));
}

#[test]
fn different_lengths() {
    assert!(!constant_time_equal(&[1, 2], &[1, 2, 3]));
    assert!(!constant_time_equal(&[1, 2, 3], &[1, 2]));
}

#[test]
fn empty_inputs() {
    assert!(constant_time_equal(&[], &[]));
    assert!(!constant_time_equal(&[], &[0]));
}
