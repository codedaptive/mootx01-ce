// classify_transcript: a drawer's transcript eligibility.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::ContentKind;

use super::TranscriptEligibility;

pub fn classify_transcript(drawer: &Drawer) -> TranscriptEligibility {
    if drawer.content_kind() == ContentKind::Transcript {
        return TranscriptEligibility::DeclaredTranscript;
    }
    fn header(line: &str) -> Option<&str> {
        let trimmed = line.trim();
        let (role, body) = trimmed.split_once(':')?;
        matches!(role.trim().to_ascii_lowercase().as_str(),
            "user" | "assistant" | "system" | "human" | "ai" | "speaker" | "agent" | "customer")
            .then_some(body)
    }
    let Some(first) = drawer.content.lines().find(|line| !line.trim().is_empty()) else {
        return TranscriptEligibility::NotTranscript;
    };
    if header(first).is_none() {
        return TranscriptEligibility::NotTranscript;
    }
    let mut turns = 0usize;
    let mut current_turn_has_body = false;
    for line in drawer.content.lines() {
        if let Some(body) = header(line) {
            if turns > 0 && !current_turn_has_body {
                return TranscriptEligibility::NotTranscript;
            }
            turns += 1;
            current_turn_has_body = !body.trim().is_empty();
        } else if turns > 0 && !line.trim().is_empty() {
            current_turn_has_body = true;
        }
    }
    if turns >= 2 && current_turn_has_body {
        TranscriptEligibility::LegacyRoleTurns
    } else {
        TranscriptEligibility::NotTranscript
    }
}
