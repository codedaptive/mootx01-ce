// verb.rs: the nine verbs of the ARIA grammar, their names and flows.

use super::VerbFlow;

/// The nine verbs of the ARIA grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verb {
    Capture,
    Reanchor,
    Mutate,
    Withdraw,
    Expunge,
    Recall,
    Propose,
    Associate,
    Learn,
}

impl Verb {
    /// All nine verbs in declaration order.
    pub const ALL: [Verb; 9] = [
        Verb::Capture,
        Verb::Reanchor,
        Verb::Mutate,
        Verb::Withdraw,
        Verb::Expunge,
        Verb::Recall,
        Verb::Propose,
        Verb::Associate,
        Verb::Learn,
    ];

    /// Lower-case method-name representation used by the surface's
    /// identity-by-name mapping.
    pub fn name(self) -> &'static str {
        match self {
            Verb::Capture => "capture",
            Verb::Reanchor => "reanchor",
            Verb::Mutate => "mutate",
            Verb::Withdraw => "withdraw",
            Verb::Expunge => "expunge",
            Verb::Recall => "recall",
            Verb::Propose => "propose",
            Verb::Associate => "associate",
            Verb::Learn => "learn",
        }
    }

    /// Who initiates the verb.
    pub fn flow(self) -> VerbFlow {
        match self {
            Verb::Capture
            | Verb::Reanchor
            | Verb::Mutate
            | Verb::Withdraw
            | Verb::Expunge
            | Verb::Recall => VerbFlow::CallerDriven,
            Verb::Propose | Verb::Associate => VerbFlow::SubstrateDriven,
            Verb::Learn => VerbFlow::GroundingDriven,
        }
    }
}
