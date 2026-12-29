/// 4-byte magic identifying an RI COUNTS blob ("RICT"). RI's accumulated state —
/// the per-term context vectors plus the document-frequency table — is
/// everything `finalize` needs, so the counts blob carries the `vocab` payload
/// under a distinct magic (a counts row can never be misread as a basis row)
/// followed by the document count and per-term df.
pub const RI_COUNTS_MAGIC: &[u8; 4] = b"RICT";
