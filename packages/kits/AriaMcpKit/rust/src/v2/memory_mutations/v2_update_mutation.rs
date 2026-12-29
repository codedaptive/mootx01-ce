//! `V2UpdateMutation`: the typed mutation of a `moot_update_memory` call.

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2UpdateMutation {
    Confirm,
    Reject,
    Contest,
    Resolve,
    Supersede,
    Revive,
    Accept,
    SetSubject(String),
    CorrectSensitivity(AdjectiveSensitivity),
    CorrectExportability(AdjectiveExportability),
}
