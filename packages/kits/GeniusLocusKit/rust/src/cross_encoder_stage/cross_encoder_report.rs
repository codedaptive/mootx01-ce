// CrossEncoderReport: the stage's report for one recall and its summary line.

use corpus_kit::encoder::{CrossEncoderEffort, RerankDirective};

use super::{CrossEncoderLimits, CrossEncoderStatus, StrictTranscriptEvidence};

/// What the stage did for one recall. Rides `GLKRecallResult::cross_encoder`;
/// `None` there means the request carried no directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossEncoderReport {
    pub status: CrossEncoderStatus,
    /// Whether the directive asked for `apply`.
    pub requested: bool,
    /// The degrade reason (`reason::*`), or for `Bypassed` and `Applied` the
    /// directive's own diagnostic code echoed back.
    pub reason: Option<String>,
    /// The directive's profile id, whether or not it is packaged.
    pub profile_id: String,
    /// `CrossEncoderProfile::model_version` of the profile that ran, when known.
    pub model_version: Option<String>,
    pub backend: Option<String>,
    /// The limits the stage ran under (zero for bypass).
    pub pool: usize,
    pub head: usize,
    pub spans: usize,
    /// Head candidates that received at least one logit.
    pub scored: usize,
    /// Whether this recall loaded the model: the first rerank, or the first after an idle release.
    pub cold_load: bool,
    /// Wall-clock milliseconds of the stage (scorer load excluded), when it ran.
    pub stage_millis: Option<u64>,
    /// Present only for an explicit strict transcript request.
    pub strict_transcript: Option<StrictTranscriptEvidence>,
    /// The recall effort level the limits came from: set when the director
    /// resolved them from the server setting (an apply on a packaged profile,
    /// not strict transcript); `None` for bypass and strict transcript.
    pub effort: Option<CrossEncoderEffort>,
    /// The candidate pick the pool was taken by, set alongside `effort`.
    pub candidate_pick: Option<crate::recall_settings::CandidatePick>,
}

impl CrossEncoderReport {
    /// A bypass report for `directive`.
    pub fn bypassed(directive: &RerankDirective) -> Self {
        Self {
            status: CrossEncoderStatus::Bypassed,
            requested: false,
            reason: directive.reason.clone(),
            profile_id: directive.profile_id.clone(),
            model_version: None,
            backend: None,
            pool: 0,
            head: 0,
            spans: 0,
            scored: 0,
            cold_load: false,
            stage_millis: None,
            strict_transcript: None,
            effort: None,
            candidate_pick: None,
        }
    }

    /// A degraded report for an `apply` that could not run.
    pub fn degraded(directive: &RerankDirective, reason: &str, limits: Option<CrossEncoderLimits>) -> Self {
        Self {
            status: CrossEncoderStatus::Degraded,
            requested: true,
            reason: Some(reason.to_string()),
            profile_id: directive.profile_id.clone(),
            model_version: None,
            backend: None,
            pool: limits.map_or(0, |l| l.pool),
            head: limits.map_or(0, |l| l.head),
            spans: limits.map_or(0, |l| l.spans),
            scored: 0,
            cold_load: false,
            stage_millis: None,
            strict_transcript: None,
            effort: None,
            candidate_pick: None,
        }
    }

    /// This report with the recall setting it ran under.
    pub fn with_setting(mut self, effort: CrossEncoderEffort, pick: crate::recall_settings::CandidatePick) -> Self {
        self.effort = Some(effort);
        self.candidate_pick = Some(pick);
        self
    }

    /// The one line the ARIA composer prints for this report. The effort and
    /// the pick are printed only when they differ from low and legacy, so a
    /// default-setting report has neither field.
    pub fn summary_line(&self) -> String {
        let mut parts = vec![
            format!("cross_encoder: {}", self.status.raw_value()),
            format!("profile={}", self.profile_id),
        ];
        if let Some(reason) = &self.reason {
            parts.push(format!("reason={reason}"));
        }
        if let Some(backend) = &self.backend {
            parts.push(format!("backend={backend}"));
        }
        if let Some(effort) = self.effort.filter(|e| *e != CrossEncoderEffort::Low) {
            parts.push(format!("effort={}", effort.as_str()));
        }
        if let Some(pick) = self.candidate_pick.filter(|p| *p != crate::recall_settings::CandidatePick::Legacy) {
            parts.push(format!("pick={}", pick.as_str()));
        }
        if self.status == CrossEncoderStatus::Applied {
            parts.push(format!("pool={}", self.pool));
            parts.push(format!("head={}", self.head));
            parts.push(format!("scored={}", self.scored));
            if self.cold_load {
                parts.push("cold_load".to_string());
            }
            if let Some(ms) = self.stage_millis {
                parts.push(format!("ms={ms}"));
            }
        }
        parts.join(" ")
    }
}
