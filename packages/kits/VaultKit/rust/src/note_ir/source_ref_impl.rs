use super::source_ref::SourceRef;

impl SourceRef {
    pub fn new(
        path: impl Into<String>,
        content_hash: impl Into<String>,
        mime: Option<String>,
        byte_size: Option<i64>,
    ) -> Self {
        Self { path: path.into(), content_hash: content_hash.into(), mime, byte_size }
    }
}
