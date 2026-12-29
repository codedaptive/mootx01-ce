// codechi:test zit
use ort::ErrorCode;

use super::list_refusal_class_from_code;
use crate::ListRefusalClass;

#[test]
fn an_error_code_maps_to_its_refusal_class() {
    let rows = [
        ("no such file", ErrorCode::NoSuchFile, ListRefusalClass::NoSuchFile),
        ("invalid protobuf", ErrorCode::InvalidProtobuf, ListRefusalClass::InvalidProtobuf),
        ("invalid graph", ErrorCode::InvalidGraph, ListRefusalClass::InvalidGraph),
        ("generic failure", ErrorCode::GenericFailure, ListRefusalClass::Other),
        ("runtime exception", ErrorCode::RuntimeException, ListRefusalClass::Other),
        ("invalid argument", ErrorCode::InvalidArgument, ListRefusalClass::Other),
    ];
    for (label, code, expected) in rows {
        assert_eq!(list_refusal_class_from_code(code), expected, "{label}");
    }
}
