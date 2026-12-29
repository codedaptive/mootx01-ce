use super::RecallRating;

impl RecallRating {
    /// Create a rating row. `updated_at` is an ISO8601 string.
    pub fn new(
        drawer_id: impl Into<String>,
        rating: f64,
        contests: i64,
        updated_at: impl Into<String>,
    ) -> Self {
        Self {
            drawer_id: drawer_id.into(),
            rating,
            contests,
            updated_at: updated_at.into(),
        }
    }
}
