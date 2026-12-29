// acceptance.rs: the verb-noun acceptance matrix (architecture spec §7.2).

use super::{Noun, Verb};

/// The verb-noun acceptance matrix (architecture spec §7.2).
pub struct Acceptance;

impl Acceptance {
    /// The verbs a shape accepts.
    pub fn verbs(noun: Noun) -> &'static [Verb] {
        match noun {
            Noun::Drawer => &[
                Verb::Capture,
                Verb::Reanchor,
                Verb::Mutate,
                Verb::Withdraw,
                Verb::Expunge,
                Verb::Recall,
            ],
            Noun::Tunnel => &[
                Verb::Capture,
                Verb::Mutate,
                Verb::Withdraw,
                Verb::Expunge,
                Verb::Recall,
            ],
            Noun::KgFact => &[Verb::Mutate, Verb::Withdraw, Verb::Expunge, Verb::Recall],
            Noun::Vector => &[],
            Noun::DiaryEntry => &[Verb::Recall],
            Noun::Proposal => &[Verb::Propose, Verb::Mutate, Verb::Withdraw, Verb::Expunge, Verb::Recall],
            Noun::Association => &[Verb::Associate, Verb::Mutate, Verb::Expunge, Verb::Recall],
            Noun::LearnedReference => &[
                Verb::Learn,
                Verb::Mutate,
                Verb::Withdraw,
                Verb::Expunge,
                Verb::Recall,
            ],
        }
    }

    /// Whether a shape accepts a verb.
    pub fn accepts(noun: Noun, verb: Verb) -> bool {
        Self::verbs(noun).contains(&verb)
    }
}
