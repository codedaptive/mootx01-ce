//! meeting_decision_extractor.rs — the controlled-decision extractor.
//!
//! The controlled-decision grammar, locked in
//! docs/reference/SUBSTRATEML_SPEC.md § 5.28.
//! Line-anchored, one decision per line; anything the grammar cannot
//! prove it understands resolves to Unknown WITH a reason — the extractor
//! never guesses, because its output feeds the typed proving lane
//! (conflict_projection) where a wrong parse would manufacture evidence.
//!
//! Three accepted forms:
//!   Decision: <entity>.<dimension> = <value>
//!   Approved <dimension> for <entity>: <value>
//!   Replaces decision <id>: <entity>.<dimension> = <value>
//!
//! Rejected to Unknown (F11/F12): pronoun entities, unregistered
//! dimensions, values the rule's normalizer refuses, quoted spans,
//! hypothetical/reported-speech markers, multiple `=`.
//!
//! This root is over 150 lines only because of its inline tests.

mod decision_reject_reason;
mod decision_reject_reason_impl;
mod extract;
mod extracted_decision;
mod finish;
mod hypothetical_markers;
mod looks_like_decision_line;
mod meeting_decision_extraction;
mod meeting_decision_extractor_id;
mod parse;
mod parse_assignment;
mod pronouns;
mod rejected_decision_line;
mod reported_speech_phrase;

pub use decision_reject_reason::DecisionRejectReason;
pub use extract::extract;
pub use extracted_decision::ExtractedDecision;
pub use meeting_decision_extraction::MeetingDecisionExtraction;
pub use meeting_decision_extractor_id::MEETING_DECISION_EXTRACTOR_ID;
pub use rejected_decision_line::RejectedDecisionLine;

#[cfg(test)]
use crate::conflict_projection::ConflictRuleRegistry;

// Golden corpus: accepted canonical values and reject reasons are the shared fixture.
// Ledger cases F11 and F12 live here per SUBSTRATEML_SPEC § 5.29.
#[cfg(test)]
mod tests {
    use super::*;

    fn reg() -> ConflictRuleRegistry {
        ConflictRuleRegistry::v01()
    }

    /// Form 1 — the bare dimension reaches the `decision:` namespace.
    #[test]
    fn form1_decision_assignment() {
        let out = extract("Decision: project-phoenix.launch_date = 2026-09-15", &reg());
        assert!(out.rejected.is_empty());
        let d = &out.decisions[0];
        assert_eq!(d.entity, "project-phoenix");
        assert_eq!(d.dimension, "decision:launch_date");
        assert_eq!(d.rule_id, "dim.decision.launch_date");
        assert_eq!(d.raw_value, "2026-09-15");
        assert_eq!(d.normalized_value.canonical_bytes(), "dt:2026-09-15");
        assert_eq!(d.replaces_id, None);
        assert_eq!(d.line, 1);
    }

    /// Form 2 — `Approved <dimension> for <entity>: <value>`.
    #[test]
    fn form2_approved_for() {
        let out = extract("Approved employer for Sarah Chen C0: Acme Robotics", &reg());
        let d = &out.decisions[0];
        assert_eq!(d.entity, "Sarah Chen C0");
        assert_eq!(d.rule_id, "dim.person.employer");
        assert_eq!(
            d.normalized_value.canonical_bytes(),
            "e:dim.person.employer#acme robotics"
        );
    }

    /// Form 3 — `Replaces decision <id>: <entity>.<dimension> = <value>`.
    #[test]
    fn form3_replaces_decision() {
        let out = extract(
            "Replaces decision abc-123: project-phoenix.budget_ceiling = 1.5m USD",
            &reg(),
        );
        let d = &out.decisions[0];
        assert_eq!(d.replaces_id.as_deref(), Some("abc-123"));
        assert_eq!(d.rule_id, "dim.decision.budget_ceiling");
        assert_eq!(d.normalized_value.canonical_bytes(), "d:1500000");
    }

    /// F11 — pronoun entity → Unknown (pronoun_entity).
    #[test]
    fn f11_pronoun_entity_rejected() {
        let out = extract("Decision: they.launch_date = 2026-09-15", &reg());
        assert!(out.decisions.is_empty());
        assert_eq!(
            out.rejected,
            vec![RejectedDecisionLine { line: 1, reason: DecisionRejectReason::PronounEntity }]
        );
    }

    /// F12 — quoted span → Unknown (quoted_span).
    #[test]
    fn f12_quoted_span_rejected() {
        let out = extract("Approved employer for Sarah Chen C0: \"Acme Robotics\"", &reg());
        assert_eq!(
            out.rejected,
            vec![RejectedDecisionLine { line: 1, reason: DecisionRejectReason::QuotedSpan }]
        );
    }

    /// F12 — hypothetical marker anywhere on the line → Unknown.
    #[test]
    fn f12_hypothetical_rejected() {
        let out = extract(
            "Decision: project-phoenix.launch_date = 2026-09-15 if the vendor confirms",
            &reg(),
        );
        assert_eq!(
            out.rejected,
            vec![RejectedDecisionLine {
                line: 1,
                reason: DecisionRejectReason::HypotheticalMarker
            }]
        );
        let reported = extract(
            "Decision: project-phoenix.launch_date = 2026-09-15 according to Sam",
            &reg(),
        );
        assert_eq!(reported.rejected[0].reason, DecisionRejectReason::HypotheticalMarker);
    }

    /// Unregistered dimension → Unknown (never a guess).
    #[test]
    fn unregistered_dimension_rejected() {
        let out = extract("Decision: project-phoenix.headcount = 12", &reg());
        assert_eq!(
            out.rejected,
            vec![RejectedDecisionLine {
                line: 1,
                reason: DecisionRejectReason::UnregisteredDimension
            }]
        );
    }

    /// Ambiguous date form → Unknown (parse_ambiguous, F10 shape).
    #[test]
    fn ambiguous_date_rejected() {
        let out = extract("Decision: project-phoenix.launch_date = 03/04/26", &reg());
        assert_eq!(
            out.rejected,
            vec![RejectedDecisionLine { line: 1, reason: DecisionRejectReason::ParseAmbiguous }]
        );
    }

    /// Multiple `=` on one line → Unknown.
    #[test]
    fn multiple_equals_rejected() {
        let out = extract(
            "Decision: project-phoenix.launch_date = 2026-09-15 = 2026-10-01",
            &reg(),
        );
        assert_eq!(
            out.rejected,
            vec![RejectedDecisionLine { line: 1, reason: DecisionRejectReason::MultipleEquals }]
        );
    }

    /// Prose lines are ignored entirely; line numbers stay 1-based
    /// transcript positions.
    #[test]
    fn prose_lines_are_ignored() {
        let transcript = "Attendees: Sarah, Noor, and the platform team.\n\
                          We talked about the launch at length.\n\
                          Decision: project-phoenix.launch_date = 2026-09-15\n\
                          Sarah stated a preference for October without objecting.\n\
                          Decision: they.launch_date = 2026-10-01";
        let out = extract(transcript, &reg());
        assert_eq!(out.decisions.len(), 1);
        assert_eq!(out.decisions[0].line, 3);
        assert_eq!(
            out.rejected,
            vec![RejectedDecisionLine { line: 5, reason: DecisionRejectReason::PronounEntity }]
        );
    }
}
