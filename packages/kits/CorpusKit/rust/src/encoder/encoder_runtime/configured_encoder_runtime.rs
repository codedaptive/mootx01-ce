use std::env::VarError;

use super::{runtime_from_setting, EncoderRuntime, ENCODER_RUNTIME_ENVIRONMENT_KEY};
use crate::encoder::EncoderError;

pub fn configured_encoder_runtime() -> Result<EncoderRuntime, EncoderError> {
    match std::env::var(ENCODER_RUNTIME_ENVIRONMENT_KEY) {
        Ok(value) => runtime_from_setting(Some(&value)),
        Err(VarError::NotPresent) => runtime_from_setting(None),
        Err(VarError::NotUnicode(value)) => runtime_from_setting(Some(&value.to_string_lossy())),
    }
}
