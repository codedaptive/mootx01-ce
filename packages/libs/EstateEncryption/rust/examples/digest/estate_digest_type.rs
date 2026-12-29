/// The whole-estate digest, with the fields ESTATEENCRYPTION_SPEC § 10.1 defines:
/// "Schema digest", "Table list", "Sequence digest" and "Total".
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct EstateDigest {
    /// (objects, digest) of the schema digest.
    pub(crate) schema: (u64, u64),
    /// (raw name, rows, digest) per listed table, in name order.
    pub(crate) tables: Vec<(String, u64, u64)>,
    /// (entries, digest). entries is None when sqlite_sequence is absent.
    pub(crate) sequence: (Option<u64>, u64),
    /// TOTAL over the schema digest, each table and the sequence digest.
    pub(crate) total: u64,
}
