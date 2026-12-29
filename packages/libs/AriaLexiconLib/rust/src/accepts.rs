use crate::{accepted_verbs, Noun, Verb};

/// Whether a shape accepts a verb.
pub fn accepts(noun: Noun, verb: Verb) -> bool {
    accepted_verbs(noun).contains(&verb)
}

#[cfg(test)]
#[path = "accepts_tests.rs"]
mod tests;
