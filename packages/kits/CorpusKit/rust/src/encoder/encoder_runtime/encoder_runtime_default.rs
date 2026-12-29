// encoder_runtime_default.rs: `impl Default for EncoderRuntime`, ONNX Runtime.

use super::EncoderRuntime;

impl Default for EncoderRuntime {
    fn default() -> Self {
        Self::Onnx
    }
}
