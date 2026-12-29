//! `impl V2ReviewDecision`: the wire spelling.

use super::V2ReviewDecision;

impl V2ReviewDecision { pub fn as_str(self) -> &'static str { match self { Self::Accept => "accept", Self::Decline => "decline" } } }
