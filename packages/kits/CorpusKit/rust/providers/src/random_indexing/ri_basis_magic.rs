/// 4-byte magic identifying a Random Indexing basis blob ("RIB1").
/// Distinct per provider so a blob can never be deserialized by the wrong
/// provider type; `from_serialized_basis` rejects a mismatch.
pub const RI_BASIS_MAGIC: &[u8; 4] = b"RIB1";
