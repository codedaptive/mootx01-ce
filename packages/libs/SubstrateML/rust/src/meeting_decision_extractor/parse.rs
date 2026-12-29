//! `parse`.

use crate::conflict_projection::ConflictRuleRegistry;

use super::finish::finish;
use super::hypothetical_markers::HYPOTHETICAL_MARKERS;
use super::parse_assignment::parse_assignment;
use super::reported_speech_phrase::REPORTED_SPEECH_PHRASE;
use super::{DecisionRejectReason, ExtractedDecision};

pub(super) fn parse(
    line: &str,
    registry: &ConflictRuleRegistry,
) -> Result<ExtractedDecision, DecisionRejectReason> {
    // Whole-line rejections first (SUBSTRATEML_SPEC §5.28): quoted spans, markers,
    // multiple `=` — these veto regardless of form.
    if line.contains('"') || line.contains('\u{201C}') || line.contains('\u{201D}')
        || line.contains('\'')
    {
        return Err(DecisionRejectReason::QuotedSpan);
    }
    let lowered = line.to_lowercase();
    let words: Vec<&str> = lowered.split(|c: char| !c.is_alphabetic()).collect();
    if HYPOTHETICAL_MARKERS.iter().any(|m| words.contains(m)) {
        return Err(DecisionRejectReason::HypotheticalMarker);
    }
    if lowered.contains(REPORTED_SPEECH_PHRASE) {
        return Err(DecisionRejectReason::HypotheticalMarker);
    }
    if line.matches('=').count() > 1 {
        return Err(DecisionRejectReason::MultipleEquals);
    }

    // Form 3 first (its prefix contains no `:` before the id).
    if let Some(rest) = line.strip_prefix("Replaces decision ") {
        let Some(colon) = rest.find(':') else {
            return Err(DecisionRejectReason::NoGrammarMatch);
        };
        let replaced_id = rest[..colon].trim();
        if replaced_id.is_empty() {
            return Err(DecisionRejectReason::NoGrammarMatch);
        }
        return parse_assignment(&rest[colon + 1..], Some(replaced_id.to_string()), registry);
    }

    // Form 1: `Decision: <entity>.<dimension> = <value>`.
    if let Some(assignment) = line.strip_prefix("Decision:") {
        return parse_assignment(assignment, None, registry);
    }

    // Form 2: `Approved <dimension> for <entity>: <value>`.
    if let Some(rest) = line.strip_prefix("Approved ") {
        let Some(for_pos) = rest.find(" for ") else {
            return Err(DecisionRejectReason::NoGrammarMatch);
        };
        let dimension_raw = &rest[..for_pos];
        let tail = &rest[for_pos + " for ".len()..];
        let Some(colon) = tail.find(':') else {
            return Err(DecisionRejectReason::NoGrammarMatch);
        };
        let entity = tail[..colon].trim();
        let value = tail[colon + 1..].trim();
        return finish(entity, dimension_raw, value, None, registry);
    }
    Err(DecisionRejectReason::NoGrammarMatch)
}
