use super::{EncoderRuntime, ENCODER_RUNTIME_ENVIRONMENT_KEY};
use crate::encoder::EncoderError;

pub(super) fn runtime_from_setting(value: Option<&str>) -> Result<EncoderRuntime, EncoderError> {
    let Some(value) = value else {
        return Ok(EncoderRuntime::default());
    };
    EncoderRuntime::parse(value).ok_or_else(|| {
        EncoderError::ModelUnavailable(format!(
            "{ENCODER_RUNTIME_ENVIRONMENT_KEY}=\"{value}\" is not a runtime this build knows (onnx)"
        ))
    })
}
