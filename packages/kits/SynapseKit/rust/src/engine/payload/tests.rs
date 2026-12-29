// codechi:test rit
//! Unit tests of `VectorPayload` and `VectorKind`.

use super::*;
use engram_lib::Engram;

#[test]
fn from_engram_round_trips() {
    let e = Engram::new(0xCAFE_BABE_DEAD_BEEF, 0x0123, 0xFFFF, 0xABCD);
    let payload = VectorPayload::from_engram(&e);
    assert_eq!(payload.kind, VectorKind::Binary);
    assert_eq!(payload.dim, 256);
    assert_eq!(payload.bytes.len(), 32);
    let decoded = payload.as_engram().unwrap();
    assert_eq!(decoded, e);
}

#[test]
fn from_f32_round_trips() {
    let vals = vec![1.0_f32, 2.0, 3.0, -1.5];
    let payload = VectorPayload::from_f32(&vals);
    assert_eq!(payload.kind, VectorKind::Float32);
    assert_eq!(payload.dim, 4);
    let decoded = payload.as_f32_vec().unwrap();
    assert_eq!(decoded, vals);
}

#[test]
fn vector_kind_raw_round_trips() {
    for (k, v) in [(VectorKind::Binary, 0), (VectorKind::Float32, 1), (VectorKind::Int8, 2)] {
        assert_eq!(k.raw(), v);
        assert_eq!(VectorKind::from_raw(v), Some(k));
    }
    assert_eq!(VectorKind::from_raw(99), None);
}

#[test]
fn as_engram_rejects_float32_payload() {
    let payload = VectorPayload::from_f32(&[1.0, 2.0]);
    assert!(payload.as_engram().is_err());
}
