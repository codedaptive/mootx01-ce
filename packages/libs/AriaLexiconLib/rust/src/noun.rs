use serde::{Deserialize, Serialize};

/// A storage shape the substrate persists. The Drawer is the noun of
/// the language; the rest are its rungs, structure about it, or the
/// products of verbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Noun {
    Drawer,
    Tunnel,
    KgFact,
    Vector,
    DiaryEntry,
    Proposal,
    Association,
    LearnedReference,
}

#[cfg(test)]
#[path = "noun_tests.rs"]
mod tests;
