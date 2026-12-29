// ShapeWhitespaceParityTests.swift
// Oracle parity for ContextShape.classify when each speaker-turn line starts with
// whitespace other than an ASCII space.
//
// Authority: Tests/ContextDistillLibTests/Oracle/record_shape_classifier.py, run with
// `python3 -I` through classify_record. The oracle TAG_LINE pattern is
//   ^\s*([A-Za-z][A-Za-z0-9_ -]{0,23}):\s*(.*)$
// Python's \s matches every str.isspace() code point, so a U+00A0 or U+001F lead-in is
// skipped before the tag exactly as an ASCII space is.
//
// The features `chars` and `average_line_chars` count every code point, lead-in
// characters included. The three variants below have the same character count, so
// they share one expected feature dictionary, which is the oracle output for each.

import Testing
@testable import ContextDistillLib

// MARK: - Tests

/// Control: an ASCII space before each speaker tag. Oracle: dialogue, four tag lines,
/// margin 13.
@Test("ContextShape.classify matches the oracle for ASCII-space lead-ins (control)")
func shapeClassify_asciiSpaceLeadInDialogue() {
    let decision = ContextShape.classify(
        " User: hello\n Assistant: hi\n User: thanks\n Assistant: ok"
    )
    #expect(decision.primary == "dialogue")
    #expect(decision.labels == ["dialogue"])
    #expect(decision.scores == oracleDialogueScores)
    #expect(decision.confidenceMargin == 13)
    #expect(decision.features == oracleDialogueFeatures)
}

/// Oracle: a U+00A0 (NO-BREAK SPACE) lead-in on each speaker line gives the same result
/// as the ASCII-space variant above: dialogue, four tag lines, margin 13.
@Test("ContextShape.classify matches the oracle for U+00A0 lead-ins on speaker turns")
func shapeClassify_noBreakSpaceLeadInDialogue() {
    let decision = ContextShape.classify(
        "\u{A0}User: hello\n\u{A0}Assistant: hi\n\u{A0}User: thanks\n\u{A0}Assistant: ok"
    )
    #expect(decision.primary == "dialogue")
    #expect(decision.labels == ["dialogue"])
    #expect(decision.scores == oracleDialogueScores)
    #expect(decision.confidenceMargin == 13)
    #expect(decision.features["tag_lines"] == 4)
    #expect(decision.features == oracleDialogueFeatures)
}

/// Oracle: a U+001F (UNIT SEPARATOR) lead-in on each speaker line gives the same result
/// as the ASCII-space variant: dialogue, four tag lines, margin 13.
@Test("ContextShape.classify matches the oracle for U+001F lead-ins on speaker turns")
func shapeClassify_unitSeparatorLeadInDialogue() {
    let decision = ContextShape.classify(
        "\u{1F}User: hello\n\u{1F}Assistant: hi\n\u{1F}User: thanks\n\u{1F}Assistant: ok"
    )
    #expect(decision.primary == "dialogue")
    #expect(decision.labels == ["dialogue"])
    #expect(decision.scores == oracleDialogueScores)
    #expect(decision.confidenceMargin == 13)
    #expect(decision.features["tag_lines"] == 4)
    #expect(decision.features == oracleDialogueFeatures)
}
