use super::EstateDiagnosticsRequest;

impl EstateDiagnosticsRequest {
    /// Decode through the shared codec: unknown keys, a non-object and a bad
    /// `estate_id` are worded identically in both ports.
    pub fn decode(value: &serving_lib::JsonValue) -> crate::v2::codec::V2DecodeResult<Self> {
        let object = crate::v2::codec::strict_object(value, ["estate_id"])?;
        Ok(Self { estate_id: crate::v2::codec::optional_uuid(object, "estate_id")? })
    }
}
