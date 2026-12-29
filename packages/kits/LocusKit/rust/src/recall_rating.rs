//! RecallRating — one drawer's Bradley-Terry rating from the end-of-day
//! tournament.
//!
//! Persisted in the `recall_ratings` table (`drawer_id TEXT PRIMARY KEY,
//! rating REAL, contests INTEGER, updated_at TEXT`). `rating` is the
//! estimator's strength for the drawer; `contests` is the running count of
//! preference observations the drawer has taken part in across every
//! tournament pass; `updated_at` is the tournament clock at the last write,
//! stored as ISO8601 TEXT per the fleet date-storage rule.

mod recall_rating_new;
mod recall_rating_struct;
mod recall_ratings_schema;
mod recall_ratings_table;

pub use self::recall_rating_struct::RecallRating;
pub use self::recall_ratings_schema::recall_ratings_schema;
pub use self::recall_ratings_table::RECALL_RATINGS_TABLE;
