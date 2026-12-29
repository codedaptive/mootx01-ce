// require_ascii_setting.rs: refuses a configured envelope identifier that is not ASCII.

/// Refuses a configured value that is not ASCII, naming the setting. The value
/// becomes an envelope identifier (`producerDeviceId`, `packageId`) that every
/// receiver refuses unless it is ASCII, so it is refused when it is set, not
/// when an envelope is later built or read.
pub(crate) fn require_ascii_setting(value: &str, setting: &str) -> Result<(), crate::GeniusLocusKitError> {
    if value.is_ascii() { return Ok(()); }
    Err(crate::GeniusLocusKitError::InvalidManifest { key: setting.into(),
        detail: "must be ASCII: it becomes a derivation envelope identifier, which every receiver refuses unless it is ASCII".into() })
}
