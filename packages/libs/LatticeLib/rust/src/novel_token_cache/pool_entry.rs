// novel_token_cache/pool_entry.rs — PoolEntry, one token and its tag in a pool submission.

use serde::{Deserialize, Serialize};

// ─── Wire-format types ────────────────────────────────────────────────────────

/// One entry in a pool submission: a token and the tag the tagger assigned it.
/// The `tag` is the uppercase Penn-style form (`"NOUN"` / `"VERB"` / `"OTHER"`)
/// per the wire format (cookbook §2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolEntry {
    pub token: String,
    pub tag: String,
}
