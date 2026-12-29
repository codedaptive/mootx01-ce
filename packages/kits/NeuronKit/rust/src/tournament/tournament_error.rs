// tournament/tournament_error.rs
//
// The `TournamentError` enum.

/// Errors raised by the fitter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TournamentError {
    /// A record had `winner == loser`. Carries the offending ID.
    SelfPairing(String),
    /// The directed win graph is not strongly connected, so the MLE is
    /// not finite (a competitor that never wins has strength −∞). Strong
    /// connectivity is the exact finiteness condition (Ford 1957; Hunter 2004 § 3).
    DisconnectedComparisonGraph,
    /// More competitors than the fitter admits. Bradley-Terry allocates
    /// dense O(n²) matrices and runs up to MAX_ITERATIONS O(n²) sweeps, so
    /// an unbounded competitor count (e.g. one preference room per
    /// attacker-created room) is a CPU/memory-exhaustion vector. Carries
    /// the offending count.
    TooManyCompetitors(usize),
}
