//! `ConflictCueResult`: the strongest cue of a screen and its score.

use super::ConflictCueKind;

/// Result of a pairwise conflict screen: the strongest cue found and a
/// confidence score in [0, 1]. `None` always carries score 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConflictCueResult {
    pub kind: ConflictCueKind,
    pub score: f32,
}
