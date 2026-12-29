use neuron_kit::{CategoryBias, PreferenceStrength};

/// What the estate leans toward and away from.
#[derive(Debug, Clone, PartialEq)]
pub struct BiasReport {
    /// Over-represented rooms (bias > 0), most-favored first.
    pub biased_for: Vec<CategoryBias>,
    /// Under-represented / avoided rooms (bias < 0), most-avoided last.
    pub biased_against: Vec<CategoryBias>,
    /// Per-room withdrawal rate (withdrawn / (active + withdrawn)), the
    /// enacted "bias against" — most-dismissed first.
    pub dismissal: Vec<(String, f64)>,
    /// Learned preference per room (Bradley-Terry over confirmations as
    /// endorsements and withdrawals as dismissals), re-centered on neutral —
    /// strongest first. `strength > 0` = preferred by curation, `< 0` =
    /// disfavored, `≈ 0` = no curation signal yet.
    pub learned: Vec<PreferenceStrength>,
}
