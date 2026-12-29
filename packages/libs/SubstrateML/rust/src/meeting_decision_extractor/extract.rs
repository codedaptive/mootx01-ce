//! `extract`: Extract every decision from `transcript` under `registry`.

use crate::conflict_projection::ConflictRuleRegistry;

use super::looks_like_decision_line::looks_like_decision_line;
use super::parse::parse;
use super::{MeetingDecisionExtraction, RejectedDecisionLine};

/// Extract every decision from `transcript` under `registry`.
pub fn extract(transcript: &str, registry: &ConflictRuleRegistry) -> MeetingDecisionExtraction {
    let mut decisions = Vec::new();
    let mut rejected = Vec::new();

    for (index, raw_line) in transcript.split('\n').enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim();
        if !looks_like_decision_line(line) {
            continue;
        }
        match parse(line, registry) {
            Ok(mut decision) => {
                decision.line = line_number;
                decisions.push(decision);
            }
            Err(reason) => rejected.push(RejectedDecisionLine { line: line_number, reason }),
        }
    }
    MeetingDecisionExtraction { decisions, rejected }
}
