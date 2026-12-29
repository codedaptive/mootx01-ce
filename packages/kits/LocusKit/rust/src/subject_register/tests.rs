// codechi:test zit
use super::*;

/// Conformance vectors: fixed subject strings and their expected verdicts,
/// run through `violations` by this test. The Swift port asserts the same
/// verdicts in `SubjectRegisterTests`, not from a shared file.
/// Verdicts only; never model text.
#[test]
fn register_conformance_vectors() {
    assert!(violations("Quarterly planning moved to Thursday; Sarah sends invites Monday.").is_empty());
    assert_eq!(violations(""), vec![SubjectViolation::Empty]);
    assert_eq!(violations("   "), vec![SubjectViolation::Empty]);
    assert_eq!(violations(" leading space subject."), vec![SubjectViolation::Untrimmed]);
    assert_eq!(
        violations("line one\nline two"),
        vec![SubjectViolation::Multiline]
    );
    let long = "x".repeat(121);
    assert_eq!(violations(&long), vec![SubjectViolation::TooLong(121)]);
    assert_eq!(
        violations("This is a note about the meeting."),
        vec![SubjectViolation::NarrativeFrame("this is a ")]
    );
    assert_eq!(
        violations("Note: deploy gate changed."),
        vec![SubjectViolation::NarrativeFrame("note: ")]
    );
    // Compound: untrimmed + narrative frame.
    assert_eq!(
        violations(" The user said the gate moved. "),
        vec![
            SubjectViolation::Untrimmed,
            SubjectViolation::NarrativeFrame("the user said "),
        ]
    );
    // Exactly at the cap: admissible.
    let exact = "y".repeat(120);
    assert!(violations(&exact).is_empty());
}
