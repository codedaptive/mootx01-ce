use super::serialize_uuid_uppercase::serialize_uuid_uppercase;

/// Public re-export of `serialize_uuid_uppercase` so sibling modules (the
/// outbound pump's `PalaceEnvelopePayload`) emit `moot_id` with the same
/// casing as `NoteIR`.
pub fn serialize_uuid_uppercase_pub<S: serde::Serializer>(
    id: &Option<uuid::Uuid>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serialize_uuid_uppercase(id, serializer)
}
