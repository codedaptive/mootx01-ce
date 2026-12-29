// brain/end_of_day_tournament/tournament_contests.rs — the contests of one
// tournament window.

use std::collections::BTreeMap;

use substrate_ml::bradley_terry::PreferenceObservation;
use uuid::Uuid;

/// The contests of one tournament window.
#[derive(Debug, Clone)]
pub struct TournamentContests {
    /// One observation per minute group with two or more distinct UUID
    /// targets: the first-listed drawer beats the rest.
    pub observations: Vec<PreferenceObservation>,

    /// Number of observations each participant took part in, keyed by the
    /// drawer's UUID (ascending order, so the written rows are deterministic).
    pub appearances: BTreeMap<Uuid, usize>,
}
