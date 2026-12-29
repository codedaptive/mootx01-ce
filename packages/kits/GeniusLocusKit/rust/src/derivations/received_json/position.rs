//! A listed position with its kind, as the structural scan reads it.

use super::Step;

/// What a listed position holds: a map (rule 3), an identifier or an integer
/// (rule 4), text or a number (rule 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind { Dictionary, Identifier, Integer, Text, Number }

pub(super) struct Position { pub(super) steps: Vec<Step>, pub(super) kind: Kind }
