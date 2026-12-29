use super::{CanonicalFactModality, CanonicalFactPolarity};
use crate::{FactAssertionKind, FactCandidate};

#[derive(Debug, Clone, PartialEq)]
pub struct CanonicalFactInput<'a> {
    pub candidate: &'a FactCandidate,
    pub polarity: CanonicalFactPolarity,
    pub modality: CanonicalFactModality,
    pub attribution: Option<String>,
}

impl<'a> CanonicalFactInput<'a> {
    pub fn asserted(candidate: &'a FactCandidate) -> Self {
        let modality = if candidate.assertion_kind == FactAssertionKind::Hypothesized {
            CanonicalFactModality::Hypothetical
        } else {
            CanonicalFactModality::Factual
        };
        Self {
            candidate,
            polarity: CanonicalFactPolarity::Positive,
            modality,
            attribution: None,
        }
    }
}
