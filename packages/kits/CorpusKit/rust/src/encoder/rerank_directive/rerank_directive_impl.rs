// rerank_directive_impl.rs: `impl RerankDirective`, the apply, bypass and strict-transcript directives.

use super::{RerankAction, RerankDirective, RerankRequirement};
use crate::encoder::cross_encoder_profile::CrossEncoderProfile;

impl RerankDirective {
    /// `apply` with the one qualified profile.
    pub fn apply(reason: Option<&str>) -> Self {
        Self {
            action: RerankAction::Apply,
            profile_id: CrossEncoderProfile::minilm_l6().model_id,
            reason: reason.map(str::to_string),
            requirement: RerankRequirement::BestEffort,
        }
    }

    /// `bypass` with the one qualified profile.
    pub fn bypass(reason: Option<&str>) -> Self {
        Self {
            action: RerankAction::Bypass,
            profile_id: CrossEncoderProfile::minilm_l6().model_id,
            reason: reason.map(str::to_string),
            requirement: RerankRequirement::BestEffort,
        }
    }

    /// The transcript operation's fixed recipe.  It is intentionally a
    /// distinct typed request: generic applies retain their degradation and
    /// fallback behaviour.
    pub fn strict_transcript(reason: Option<&str>) -> Self {
        Self {
            action: RerankAction::Apply,
            profile_id: CrossEncoderProfile::minilm_l6().model_id,
            reason: reason.map(str::to_string),
            requirement: RerankRequirement::StrictTranscript,
        }
    }

    pub fn is_strict_transcript(&self) -> bool {
        self.requirement == RerankRequirement::StrictTranscript
    }
}
