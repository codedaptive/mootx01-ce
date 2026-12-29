// codechi:test zit
use super::*;
use crate::encoder::EncoderError;

#[test]
fn runtime_setting_contract() {
    assert_eq!(EncoderRuntime::default(), EncoderRuntime::Onnx);
    for (value, expected) in [
        (" onnx ", Some(EncoderRuntime::Onnx)),
        ("candle", None),
        ("coreml", None),
    ] {
        assert_eq!(EncoderRuntime::parse(value), expected, "parse {value:?}");
    }
    for (runtime, expected) in [(EncoderRuntime::Onnx, "onnx")] {
        assert_eq!(runtime.to_string(), expected, "display {runtime:?}");
    }
    for (value, expected, rejected) in [
        (None, Some(EncoderRuntime::Onnx), None),
        (Some("onnx"), Some(EncoderRuntime::Onnx), None),
        (Some("candle"), None, Some("candle")),
        (Some("coreml"), None, Some("coreml")),
        (Some(""), None, Some("")),
    ] {
        match (runtime_from_setting(value), expected, rejected) {
            (Ok(actual), Some(expected), None) => assert_eq!(actual, expected, "setting {value:?}"),
            (Err(EncoderError::ModelUnavailable(message)), None, Some(name)) => {
                assert!(message.contains(name), "setting {value:?}: {message}");
            }
            (result, _, _) => panic!("setting {value:?}: unexpected result {result:?}"),
        }
    }
}
