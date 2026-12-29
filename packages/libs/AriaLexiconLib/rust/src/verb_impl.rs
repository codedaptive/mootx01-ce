use crate::{Flow, Verb};

impl Verb {
    /// All nine verbs, in declaration order.
    pub const ALL: [Verb; 9] = [
        Verb::Capture, Verb::Reanchor, Verb::Mutate, Verb::Withdraw, Verb::Expunge,
        Verb::Recall, Verb::Propose, Verb::Associate, Verb::Learn,
    ];

    /// The wire string for this verb. serde produces the same string.
    pub fn as_str(self) -> &'static str {
        match self {
            Verb::Capture   => "capture",
            Verb::Reanchor  => "reanchor",
            Verb::Mutate    => "mutate",
            Verb::Withdraw  => "withdraw",
            Verb::Expunge   => "expunge",
            Verb::Recall    => "recall",
            Verb::Propose   => "propose",
            Verb::Associate => "associate",
            Verb::Learn     => "learn",
        }
    }

    /// The flow that starts this verb: caller, substrate, or grounding.
    pub fn flow(self) -> Flow {
        match self {
            Verb::Capture | Verb::Reanchor | Verb::Mutate
            | Verb::Withdraw | Verb::Expunge | Verb::Recall => Flow::CallerDriven,
            Verb::Propose | Verb::Associate => Flow::SubstrateDriven,
            Verb::Learn => Flow::GroundingDriven,
        }
    }
}

#[cfg(test)]
#[path = "verb_impl_tests.rs"]
mod tests;
