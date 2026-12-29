use uuid::Uuid;

use crate::v2::codec::canonical_uuid;

pub(super) fn serialize_uuid<S>(value: &Uuid, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer { serializer.serialize_str(&canonical_uuid(*value)) }
