//! ConnectedRecall, the `recall_connected` recipe: multi-hop retrieval by
//! graph diffusion over the estate's connection structure.
//!
//! WHY: similarity search measures local geometric distance to the QUESTION,
//! so it finds hop one of a multi-hop question and misses the answer turn
//! that shares no words with it. The deterministic fix is structural: seed a
//! random walk with restart (Monte Carlo personalized PageRank —
//! `substrate_ml::random_walks`, FNV-derived RNG seeds, bit-reproducible) at
//! the top scored hits and diffuse through the connection graph.
//!
//! THE GRAPH (Bob's ruling): tunnels are high-confidence edges (obvious and
//! human-validated). Dream-produced Association rows are PENDING-review
//! candidates, about 2–3% less confident. Both are walked. The ~0.975
//! association discount is recorded, NOT applied: the walk samples neighbors
//! uniformly, and a 2–3% edge preference is below Monte Carlo visit-count
//! resolution.
//!
//! COST MODEL: this recipe IS the expensive path; callers escalate to it
//! for hard, infrequent bridge questions. Triggers stay caller-side.

mod connected_default_restart;
mod connected_default_seeds;
mod connected_default_steps;
mod connected_match;
mod run_connected_recall;

pub use connected_default_restart::CONNECTED_DEFAULT_RESTART;
pub use connected_default_seeds::CONNECTED_DEFAULT_SEEDS;
pub use connected_default_steps::CONNECTED_DEFAULT_STEPS;
pub use connected_match::ConnectedMatch;
pub use run_connected_recall::run_connected_recall;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
