//! Bias, the "what you lean toward and away from" recipe (Lens 4,
//! Preference & judgment). Three signals over the estate:
//!   - REPRESENTATION: each room's share of the active set vs a reference,
//!     signed (NeuronKit `representation_bias`) — over-weighted = bias FOR,
//!     under-weighted/absent = bias AGAINST.
//!   - DISMISSAL: each room's withdrawal rate — what you actively take back.
//!     A high dismissal rate is "bias against" you enacted, not just absence.
//!   - LEARNED PREFERENCE: a Bradley-Terry utility per room fitted from actual
//!     CURATION choices — confirmations as endorsements, withdrawals as
//!     dismissals (NeuronKit `learned_preference`). This is preference REVEALED
//!     BY CURATION, distinct from representation's capture-volume share: a room
//!     captured heavily but never confirmed ranks high in representation yet
//!     low here — "what you actually keep vs what merely accumulates."
//!
//! Pure sequencing: three recalls via GLK (active, confirmed, withdrawn) plus
//! NeuronKit `representation_bias` and `learned_preference`. Read-only.

mod bias_report;
mod run_bias;

pub use bias_report::BiasReport;
pub use run_bias::run_bias;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
