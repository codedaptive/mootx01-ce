/// The user's TypeSafe API key. Its `Debug` is redacted; only the transport
/// reads `value`, for the `Authorization` header.
#[derive(Clone, PartialEq, Eq)]
pub struct JevKey(String);

impl JevKey {
    /// A key over `value`, trimmed; `None` when it is empty or holds a
    /// character outside visible ASCII (the key goes into an HTTP header, so a
    /// space, a control character or a line break is refused). Swift twin:
    /// `JevKey.init(_:)`.
    pub fn new(value: &str) -> Option<Self> {
        let trimmed = value.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
            return None;
        }
        Some(Self(trimmed.to_string()))
    }
    /// The key, for the transport alone.
    pub fn value(&self) -> &str { &self.0 }
}

impl std::fmt::Debug for JevKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("<redacted>") }
}
