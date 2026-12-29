// encoder_runtime_impl.rs: `impl EncoderRuntime`, the setting's spelling and its parse.

use super::EncoderRuntime;

impl EncoderRuntime {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Onnx => "onnx",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "onnx" => Some(Self::Onnx),
            _ => None,
        }
    }
}
