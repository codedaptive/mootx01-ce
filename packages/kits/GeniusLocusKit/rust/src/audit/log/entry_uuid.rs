// audit/log/entry_uuid.rs — the 16-byte row UUID newtype.

/// 16-byte UUID, held as a fixed-length array. The content hash hashes
/// these bytes in order, so the layout is wire format.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct EntryUUID(pub [u8; 16]);
