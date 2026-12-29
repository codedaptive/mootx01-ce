// source_set_digest.rs: `SourceSetDigest`, the order-independent member digest, and its wire form.

/// Store one running sum and source identity/counts; source vectors stay in Synapse.
/// Order-independent digest of a set of member strings. Each member's SHA-256
/// is read as four big-endian 64-bit words and added word-wise (wrapping, mod
/// 2^64) into a running sum; removing a member subtracts the same words.
/// Addition commutes, so the digest depends only on which members are
/// present, never on the order they arrived, and an insert or a remove costs
/// O(1) whatever the set size. `count` is the number of members. Encoded as
/// `{"count": n, "sum": "<64 lowercase hex>"}`. Conformance vectors for this digest are
/// shared with the Swift port in `SharedVectors/source_set_digest_vectors.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "SourceSetDigestWire", into = "SourceSetDigestWire")]
pub struct SourceSetDigest {
    pub count: usize,
    pub words: [u64; 4],
}
#[derive(serde::Serialize, serde::Deserialize)]
struct SourceSetDigestWire { count: usize, sum: String }
impl From<SourceSetDigest> for SourceSetDigestWire {
    fn from(d: SourceSetDigest) -> Self { Self { count: d.count, sum: d.hex() } }
}
impl TryFrom<SourceSetDigestWire> for SourceSetDigest {
    type Error = String;
    fn try_from(w: SourceSetDigestWire) -> Result<Self, String> {
        if w.sum.len() != 64 || !w.sum.is_ascii() { return Err("sum must be 64 hex characters".into()); }
        let mut words = [0u64; 4];
        for (i, word) in words.iter_mut().enumerate() {
            *word = u64::from_str_radix(&w.sum[i * 16..i * 16 + 16], 16).map_err(|e| e.to_string())?;
        }
        Ok(Self { count: w.count, words })
    }
}
impl SourceSetDigest {
    /// Add one member. The caller owns set semantics: inserting a member
    /// already present counts it twice.
    pub fn insert(&mut self, member: &str) { self.fold(member, true); }
    /// Remove one member that `insert` added.
    pub fn remove(&mut self, member: &str) { self.fold(member, false); }
    /// The four sum words as 64 lowercase hex characters, high word first.
    pub fn hex(&self) -> String { self.words.iter().map(|w| format!("{w:016x}")).collect() }
    /// The revision a set publishes: the lowercase SHA-256 hex of
    /// `"<label>|<count>|<hex>"`. The label names what the set is a set of,
    /// so two sets with the same members under different labels differ.
    pub fn revision(&self, label: &str) -> String {
        crate::content::content_digest(&format!("{label}|{}|{}", self.count, self.hex()))
    }
    fn fold(&mut self, member: &str, adding: bool) {
        let bytes = substrate_kernel::sha256::hash(member.as_bytes());
        for (i, word) in self.words.iter_mut().enumerate() {
            let value = u64::from_be_bytes(bytes[i * 8..i * 8 + 8].try_into().expect("8 bytes"));
            *word = if adding { word.wrapping_add(value) } else { word.wrapping_sub(value) };
        }
        if adding { self.count += 1; } else { self.count = self.count.saturating_sub(1); }
    }
}
