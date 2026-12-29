//! `Script`: how `FakeEstate` answers an expunge of one row.

use crate::community::review::ReviewExpungeOutcome;

#[derive(Clone)]
pub enum Script { Accepted, Other, Outcome(ReviewExpungeOutcome) }
