// codechi:test rit
use persistence_kit::TypedValue;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use convergence_kit::SyncValueBox;
use uuid::Uuid;

#[test]
fn typed_value_null_roundtrips() {
    let v = TypedValue::Null;
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_int_roundtrips() {
    let v = TypedValue::Int(42);
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_bitmap_roundtrips() {
    let v = TypedValue::Bitmap(0xDEAD_BEEF);
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_text_roundtrips() {
    let v = TypedValue::Text("hello, sync".to_string());
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_blob_roundtrips() {
    let v = TypedValue::Blob(vec![0xCA, 0xFE, 0xBA, 0xBE]);
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_uuid_roundtrips() {
    let id = Uuid::new_v4();
    let v = TypedValue::Uuid(id);
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_hlc_roundtrips() {
    let h = HLC { physical_time: 1_234, logical_count: 5, node_id: 7 };
    let v = TypedValue::Hlc(h);
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_fingerprint_roundtrips() {
    let fp = Fingerprint256::new(0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD);
    let v = TypedValue::Fingerprint(fp);
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}

#[test]
fn typed_value_array_roundtrips() {
    let v = TypedValue::Array(vec![
        TypedValue::Int(1),
        TypedValue::Text("two".to_string()),
        TypedValue::Bool(true),
    ]);
    let box_v: SyncValueBox = v.clone().into();
    let back = TypedValue::try_from(box_v).expect("in-range box must convert");
    assert_eq!(v, back);
}
