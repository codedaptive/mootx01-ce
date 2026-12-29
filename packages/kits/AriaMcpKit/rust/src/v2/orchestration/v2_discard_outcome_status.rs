//! The outcome of one requested branch discard.
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum V2DiscardOutcomeStatus { Discarded, AlreadyDiscarded, WinnerSkipped, Unknown, Failed }
