// codechi:test zit
//! Atoms: speaker-turn parsing with a U+001F lead.

use context_distill_lib::atoms::{speaker_turns, SpeakerTurn};

/// Two speaker turns on U+001F-prefixed lines.
///
/// Oracle `_speaker_turns`: turn 0 is (start 0, end 13, first_line_end 13,
/// body_start 7, "user"); turn 1 is (13, 28, 28, 25, "assistant").
///
/// Python's `\s` covers U+001F, so the oracle returns both lines as speaker
/// turns. `atoms::speaker_turns` must do the same.
#[test]
fn atoms_speaker_turns_accept_1f_prefixed_labels() {
    let source: Vec<char> = "\u{1f}User: hello\n\u{1f}Assistant: hi\n".chars().collect();
    let turns = speaker_turns(&source);
    assert_eq!(
        turns,
        vec![
            SpeakerTurn {
                start: 0,
                end: 13,
                first_line_end: 13,
                body_start: 7,
                speaker: "user".to_string(),
            },
            SpeakerTurn {
                start: 13,
                end: 28,
                first_line_end: 28,
                body_start: 25,
                speaker: "assistant".to_string(),
            },
        ]
    );
}

/// Atoms control: the same two turns with no U+001F lead match the oracle.
///
/// Oracle `_speaker_turns`: (0, 12, 12, 6, "user") and (12, 26, 26, 23, "assistant").
#[test]
fn atoms_speaker_turns_plain_labels_control() {
    let source: Vec<char> = "User: hello\nAssistant: hi\n".chars().collect();
    let turns = speaker_turns(&source);
    assert_eq!(
        turns,
        vec![
            SpeakerTurn {
                start: 0,
                end: 12,
                first_line_end: 12,
                body_start: 6,
                speaker: "user".to_string(),
            },
            SpeakerTurn {
                start: 12,
                end: 26,
                first_line_end: 26,
                body_start: 23,
                speaker: "assistant".to_string(),
            },
        ]
    );
}
