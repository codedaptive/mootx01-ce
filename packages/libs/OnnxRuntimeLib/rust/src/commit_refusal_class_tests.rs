// codechi:test zit
use ort::ErrorCode;

use super::commit_refusal_class;
use crate::ListRefusalClass;

#[test]
fn a_commit_error_maps_to_its_refusal_class() {
    let rows = [
        ("no such file", ErrorCode::NoSuchFile, "Load model from /m/model.onnx failed: no such file", ListRefusalClass::NoSuchFile),
        ("invalid protobuf", ErrorCode::InvalidProtobuf, "Protobuf parsing failed.", ListRefusalClass::InvalidProtobuf),
        ("invalid graph", ErrorCode::InvalidGraph, "Load model from /m/model.onnx failed: node has no input", ListRefusalClass::InvalidGraph),
        (
            "failure with no graph",
            ErrorCode::GenericFailure,
            "Load model from /m/model.onnx failed:/onnxruntime/core/graph/model.cc:187 onnxruntime::Model::Model(ModelProto &&, ...) ModelProto does not have a graph.",
            ListRefusalClass::InvalidGraph,
        ),
        ("failure with other text", ErrorCode::GenericFailure, "CoreML compile failed", ListRefusalClass::Other),
        ("runtime exception with no graph text", ErrorCode::RuntimeException, "ModelProto does not have a graph.", ListRefusalClass::Other),
    ];
    for (label, code, message, expected) in rows {
        assert_eq!(commit_refusal_class(&ort::Error::new_with_code(code, message)), expected, "{label}");
    }
}
