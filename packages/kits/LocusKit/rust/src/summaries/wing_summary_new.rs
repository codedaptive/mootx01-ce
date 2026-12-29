use super::WingSummary;

impl WingSummary {
    pub fn new(name: impl Into<String>, drawer_count: i64, room_count: i64) -> Self {
        Self {
            name: name.into(),
            drawer_count,
            room_count,
        }
    }
}
