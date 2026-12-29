// `Asset`: one served dashboard asset.

/// One served asset: its body text and its HTTP `Content-Type`.
pub struct Asset {
    pub body: String,
    pub content_type: &'static str,
}
