//! Standing signal 7 (end-of-day-tournament): folds the day's recall traces
//! into per-drawer Bradley-Terry ratings stored in `recall_ratings`.
//!
//! The grouping and the fold are pure functions over the trace window and the
//! stored ratings; the estate read/write glue is
//! `EstateCoordinator::end_of_day_tournament` (coordinator/end_of_day_tournament.rs).

mod fold_ratings;
mod group_contests;
mod row_id;
mod tournament_contests;
mod tournament_report;
mod tournament_window_seconds;

pub use fold_ratings::fold_ratings;
pub use group_contests::group_contests;
pub use tournament_contests::TournamentContests;
pub use tournament_report::TournamentReport;
pub use tournament_window_seconds::TOURNAMENT_WINDOW_SECONDS;
