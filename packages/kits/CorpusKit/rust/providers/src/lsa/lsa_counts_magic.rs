/// 4-byte magic identifying an LSA COUNTS blob ("LSAC"). The counts blob holds
/// only the lightweight trigger anchors (vocabulary + document count), not the
/// SVD basis; the heavy TF matrix is re-tokenized at refactor.
pub const LSA_COUNTS_MAGIC: &[u8; 4] = b"LSAC";
