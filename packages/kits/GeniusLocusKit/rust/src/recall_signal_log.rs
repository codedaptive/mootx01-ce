//! DEVELOPER MODE emits the current "best" version of the search results and
//! dumps all the signals to a log file, so the math can be analysed for
//! improvements without re-running the data. Developer mode may produce
//! different answers from non-developer mode; that is EXPECTED BEHAVIOUR,
//! because new algorithms are tested in developer mode without breaking the
//! main product behaviour.
//!
//! The recall signal log: developer mode's record of every scored recall
//! (every path that calls the Ranker, `recall_ranker.rs`), written by the
//! Ranker when a host has configured a log for the estate. The schema: per
//! scored recall one query header line (kind, runId, query, formula,
//! scoring, pool, denseFactor, parameters, budget, laneWeights, formulas)
//! then one row line per pool slot (query, id, selectedRank, formula, final,
//! raw, the normalised lane columns, the raw span and cross columns or null
//! when not scored, the cold-path columns, sources, the per-lane ranks, the
//! per-provider dense cosines, the pre-scaling magnitudes or null, then
//! formulaScores and formulaRanks: every library formula's score and rank
//! for the row, ADR-034), same key
//! order, numbers printed with six decimals, so the same recall writes the
//! same bytes. Compiled only
//! with the `developer` feature. Off unless configured; never affects
//! ranking; a write failure is printed and swallowed, never returned into a
//! recall.

mod append;
mod configure_signal_log;
mod default_door;
mod door_path;
mod header;
mod json_text;
mod lane_weight_keys;
mod line;

pub(crate) use append::append;
pub(crate) use default_door::DEFAULT_DOOR;
pub(crate) use door_path::door_path;
pub(crate) use header::header;
pub use lane_weight_keys::LANE_WEIGHT_KEYS;
pub(crate) use line::line;
