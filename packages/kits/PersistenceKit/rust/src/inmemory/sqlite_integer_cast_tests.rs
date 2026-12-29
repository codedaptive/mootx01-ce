use super::sqlite_integer_cast;
use crate::types::TypedValue;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use uuid::Uuid;

#[test]
fn sqlite_integer_cast_cases() {
    let cases = [
        (TypedValue::Null, None),
        (TypedValue::Int(-42), Some(-42)),
        (TypedValue::Bitmap(15), Some(15)),
        (TypedValue::Bool(true), Some(1)),
        (TypedValue::Bool(false), Some(0)),
        (TypedValue::Hlc(HLC::from_packed(u64::MAX)), Some(-1)),
        (TypedValue::Float(3.9), Some(3)),
        (TypedValue::Float(-1.9), Some(-1)),
        (TypedValue::Float(1e20), Some(i64::MAX)),
        (TypedValue::Float(-1e20), Some(i64::MIN)),
        (TypedValue::Float(f64::INFINITY), Some(i64::MAX)),
        (TypedValue::Float(f64::NEG_INFINITY), Some(i64::MIN)),
        (TypedValue::Float(f64::NAN), None),
        (TypedValue::Text("  -12abc".into()), Some(-12)),
        (TypedValue::Text("+7".into()), Some(7)),
        (TypedValue::Text("0x1A".into()), Some(0)),
        (TypedValue::Text("abc".into()), Some(0)),
        (TypedValue::Text("9999999999999999999999999".into()), Some(i64::MAX)),
        (TypedValue::Text("-9999999999999999999999999".into()), Some(i64::MIN)),
        (TypedValue::Blob(vec![0x31]), Some(1)),
        (TypedValue::Json(b"-12x".to_vec()), Some(-12)),
        (TypedValue::Fingerprint(Fingerprint256 {
            block0: 0x0000000000613635,
            block1: 0,
            block2: 0,
            block3: 0,
        }), Some(56)),
        (TypedValue::Uuid(Uuid::from_bytes([0x12, 0x34, 0x56, 0x78, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])), Some(12345678)),
        (TypedValue::Timestamp(0), Some(1970)),
        (TypedValue::Array(vec![TypedValue::Int(5)]), Some(0)),
    ];
    for (value, expected) in cases {
        assert_eq!(sqlite_integer_cast(&value), expected, "{value:?}");
    }
}
