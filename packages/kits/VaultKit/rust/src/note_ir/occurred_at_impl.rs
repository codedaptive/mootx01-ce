use super::occurred_at::OccurredAt;

impl OccurredAt {
    pub fn new(iso8601: impl Into<String>) -> Self {
        Self { iso8601: iso8601.into() }
    }
}
