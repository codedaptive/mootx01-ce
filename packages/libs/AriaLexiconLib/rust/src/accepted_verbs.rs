use crate::{Noun, Verb};

/// The verbs a shape accepts (architecture spec section 7.2), in matrix row
/// order; producing verbs appear first. Membership, not order, is the contract
/// (INTERFACE §8). A Vector is substrate-managed and not directly
/// verb-addressable, so it accepts none.
pub fn accepted_verbs(noun: Noun) -> Vec<Verb> {
    use Verb::*;
    let set: &[Verb] = match noun {
        Noun::Drawer => &[Capture, Reanchor, Mutate, Withdraw, Expunge, Recall],
        Noun::Tunnel => &[Capture, Mutate, Withdraw, Expunge, Recall],
        Noun::KgFact => &[Mutate, Withdraw, Expunge, Recall],
        Noun::Vector => &[],
        Noun::DiaryEntry => &[Recall],
        // Propose is the substrate-driven verb that creates a proposal.
        Noun::Proposal => &[Propose, Mutate, Withdraw, Expunge, Recall],
        // Associate is the substrate-driven verb that records an association.
        Noun::Association => &[Associate, Mutate, Expunge, Recall],
        Noun::LearnedReference => &[Learn, Mutate, Withdraw, Expunge, Recall],
    };
    set.to_vec()
}

#[cfg(test)]
#[path = "accepted_verbs_tests.rs"]
mod tests;
