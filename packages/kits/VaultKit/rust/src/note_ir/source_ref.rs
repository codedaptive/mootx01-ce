use serde::{Deserialize, Serialize};

/// A pointer to an external source artifact — a file reference, never
/// the bytes.
///
/// VaultKit references attachments by path + content hash rather than copying
/// blobs into the substrate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRef {
    /// Filesystem (or vault-relative) path of the referenced artifact.
    pub path: String,

    /// Content hash of the artifact. Format is adapter-defined; the
    /// Obsidian adapter does not populate this.
    #[serde(rename = "contentHash")]
    pub content_hash: String,

    /// MIME type of the artifact, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,

    /// Size of the artifact in bytes, when known.
    #[serde(rename = "byteSize", default, skip_serializing_if = "Option::is_none")]
    pub byte_size: Option<i64>,
}
