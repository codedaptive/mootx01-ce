/// One drawer's Bradley-Terry rating from the end-of-day tournament.
#[derive(Debug, Clone, PartialEq)]
pub struct RecallRating {
    /// The rated drawer's identifier (`recall_ratings.drawer_id`).
    pub drawer_id: String,

    /// Bradley-Terry strength for the drawer.
    pub rating: f64,

    /// Number of preference observations the drawer has appeared in.
    pub contests: i64,

    /// Clock of the tournament pass that last wrote this row, as an
    /// ISO8601 string (TEXT in SQLite).
    pub updated_at: String,
}
