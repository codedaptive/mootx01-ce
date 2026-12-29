mod configured_encoder_runtime;
mod encoder_runtime_default;
mod encoder_runtime_display;
mod encoder_runtime_environment_key;
mod encoder_runtime_impl;
mod runtime_from_setting;

pub use configured_encoder_runtime::configured_encoder_runtime;
pub use encoder_runtime_environment_key::ENCODER_RUNTIME_ENVIRONMENT_KEY;
use runtime_from_setting::runtime_from_setting;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EncoderRuntime {
    Onnx,
}

#[cfg(test)]
mod tests;
