// codechi:test zit
//! add_payload and add_payloads refuse non-finite floats; binary writes are unaffected.

use super::*;

#[test]
fn add_payload_refuses_nan_and_infinities() {
    let store = make_store();
    for (index, bad) in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY].into_iter().enumerate() {
        let item = format!("bad-{index}");
        let payload = VectorPayload::from_f32(&[1.0, bad, 0.0]);
        assert!(is_non_finite(store.add_payload(&item, 0, &payload, "f-m", "1", NOW)));
        assert!(!stored(&store, &item, "f-m"));
    }
    // A finite Float32 payload still writes.
    store.add_payload("good", 0, &VectorPayload::from_f32(&[1.0, 0.0, 0.0]), "f-m", "1", NOW).unwrap();
    assert!(stored(&store, "good", "f-m"));
}

#[test]
fn add_payload_refuses_non_finite_container_kind() {
    let store = make_store();
    let raw = VectorPayload::from_f32(&[0.0, f32::NAN]);
    let payload = VectorPayload { kind: VectorKind::Container, dim: raw.dim, bytes: raw.bytes, scale: None };
    assert!(is_non_finite(store.add_payload("c", 0, &payload, "c-m", "1", NOW)));
    assert!(!stored(&store, "c", "c-m"));
}

#[test]
fn int8_scale_must_be_finite() {
    let store = make_store();
    let bytes: Vec<u8> = [1i8, 2, 3].iter().map(|q| *q as u8).collect();
    let bad = VectorPayload { kind: VectorKind::Int8, dim: 3, bytes: bytes.clone(), scale: Some(f32::INFINITY) };
    assert!(is_non_finite(store.add_payload("q", 0, &bad, "q-m", "1", NOW)));
    assert!(!stored(&store, "q", "q-m"));
    let good = VectorPayload { kind: VectorKind::Int8, dim: 3, bytes, scale: Some(0.5) };
    store.add_payload("q", 0, &good, "q-m", "1", NOW).unwrap();
    assert!(stored(&store, "q", "q-m"));
}

#[test]
fn binary_write_unaffected() {
    let store = make_store();
    // All-ones words read as f32 would be NaN; binary is not float.
    let engram = Engram::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    store.add_vector("b", &engram, "b-m", "1", NOW).unwrap();
    assert_eq!(store.get_vector("b", "b-m").unwrap(), Some(engram));
}

#[test]
fn add_payloads_batch_is_all_or_nothing() {
    let store = make_store();
    let batch = [float_input("a", &[1.0, 0.0]), float_input("b", &[0.0, f32::NAN]), float_input("c", &[0.0, 1.0])];
    assert!(is_non_finite(store.add_payloads(&batch)));
    for item in ["a", "b", "c"] {
        assert!(!stored(&store, item, "f-m"));
    }
}
