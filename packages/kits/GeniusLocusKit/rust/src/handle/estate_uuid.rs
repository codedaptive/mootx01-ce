// handle/estate_uuid.rs — the EstateUuid byte-array identifier.

/// Stable identifier for an opened estate, drawn from the manifest's
/// `estate_uuid`. Stored as a `[u8; 16]` byte array, not `uuid::Uuid`, so
/// this type does not depend on the uuid crate.
pub type EstateUuid = [u8; 16];
