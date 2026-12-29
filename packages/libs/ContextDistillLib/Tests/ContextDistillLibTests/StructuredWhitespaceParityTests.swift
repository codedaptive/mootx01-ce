// StructuredWhitespaceParityTests.swift
//
// Python whitespace parity on the public structured and intent atom entry
// points. Every expected value is the frozen Python oracle's output, produced
// from Tests/ContextDistillLibTests/Oracle/ with `python3 -I` and the call shown
// above each test. The blank-line checks follow Python's str.strip() and
// str.isspace() set (U+0009-000D, U+001C-001F, U+0020, U+0085, ...), so a line
// holding only U+0085 or U+001C-001F is blank, exactly as in the oracle.

import Testing
@testable import ContextDistillLib

// MARK: - Top-level blank line (U+0085)

@Test func structuredAtomsLeadingNELLineIsBlank() {
    // Oracle: d._structured_atoms("\x85\nFirst note.")
    //   -> [0: paragraph 2..13 'First note.'], unsupported []
    let (atoms, unsupported) = structuredAtoms("\u{85}\nFirst note.")
    #expect(spanLabels(atoms) == ["2-13:paragraph"])
    #expect(unsupported.isEmpty)
}

// MARK: - Paragraph continuation breaks on a blank-like line

@Test func structuredAtomsNELLineBreaksParagraph() {
    // Oracle: d._structured_atoms("First note.\n\x85\nSecond note.")
    //   -> [0: paragraph 0..12 'First note.\n'; 1: paragraph 14..26 'Second note.']
    let (atoms, unsupported) = structuredAtoms("First note.\n\u{85}\nSecond note.")
    #expect(spanLabels(atoms) == ["0-12:paragraph", "14-26:paragraph"])
    #expect(unsupported.isEmpty)
}

@Test func structuredAtomsUnitSeparatorLineBreaksParagraph() {
    // Oracle: d._structured_atoms("First note.\n\x1c\nSecond note.")
    //   -> [0: paragraph 0..12 'First note.\n'; 1: paragraph 14..26 'Second note.']
    let (atoms, unsupported) = structuredAtoms("First note.\n\u{1C}\nSecond note.")
    #expect(spanLabels(atoms) == ["0-12:paragraph", "14-26:paragraph"])
    #expect(unsupported.isEmpty)
}

// MARK: - Block continuation keeps going across a U+001C line

@Test func structuredAtomsUnitSeparatorLineKeepsIndentedCodeBlock() {
    // Oracle: d._structured_atoms("    code one\n\x1c\n    code two")
    //   -> [0: indented-code 0..27 whole text], unsupported []
    let (atoms, unsupported) = structuredAtoms("    code one\n\u{1C}\n    code two")
    #expect(spanLabels(atoms) == ["0-27:indented-code"])
    #expect(unsupported.isEmpty)
}

@Test func structuredAtomsUnitSeparatorLineKeepsListItem() {
    // Oracle: d._structured_atoms("- item one\n\x1c\n  continued")
    //   -> [0: list-item 0..24 whole text], unsupported []
    let (atoms, unsupported) = structuredAtoms("- item one\n\u{1C}\n  continued")
    #expect(spanLabels(atoms) == ["0-24:list-item"])
    #expect(unsupported.isEmpty)
}

@Test func structuredAtomsUnitSeparatorLineKeepsDiagram() {
    // Oracle: d._structured_atoms("Client --> Server\n\x1c\nServer --> DB")
    //   -> [0: diagram 0..33 whole text], unsupported []
    let (atoms, unsupported) = structuredAtoms("Client --> Server\n\u{1C}\nServer --> DB")
    #expect(spanLabels(atoms) == ["0-33:diagram"])
    #expect(unsupported.isEmpty)
}

// MARK: - Dialogue prefix made only of Python whitespace

@Test func intentAtomsNewlinePrefixIsNotDialogueContext() {
    // Oracle: d._intent_atoms("\n\nUser: What is the Q3 budget?\nAssistant: The budget is 40k.")
    //   -> [0: substantive-user-turn 2..31 'User: What is the Q3 budget?\n';
    //       1: answer-paragraph 31..60 'Assistant: The budget is 40k.']
    //   hard [0, 1], coverage [1], unsupported []
    // The two leading newlines are whitespace, so no dialogue-prefix atom is emitted.
    let result = intentAtoms("\n\nUser: What is the Q3 budget?\nAssistant: The budget is 40k.")
    #expect(spanLabels(result.atoms) == ["2-31:substantive-user-turn", "31-60:answer-paragraph"])
    #expect(result.unsupported.isEmpty)
}

// MARK: - Empty core from a source that is only a U+0085 line

@Test func intentSpanNELOnlySourceHasEmptyCore() {
    // Oracle: d.intent_span("\x85", "")
    //   -> core '', selected spans [], empty_core True, unsupported []
    // The U+0085 line is blank, so no atom is selected and the core stays empty.
    let result = intentSpan("\u{85}", trailer: "")
    #expect(result.core.isEmpty)
    #expect(result.selectedSpans.isEmpty)
}

// MARK: - Fence marker under indentation (speakerTurns and structuredAtoms)
//
// The fence marker is the first character of the fence token (group 1 of
// FENCE_OPEN_RE), not the first character of the opening line. Leading whitespace
// is not the fence character, so an indented opener keeps its own marker, and the
// closer with that marker ends the fence at any indentation. Each entry point has
// four cases: an indented backtick opener with a closer at another indentation, a
// tab-indented tilde opener with a differently indented closer, an indented
// mismatched marker that must not close the fence, and an unindented control. Every
// case has content after the fence.
//
// Reproduce a case from packages/libs/ContextDistillLib with, for example:
//   python3 -I -c 'import sys; sys.path.insert(0, "Tests/ContextDistillLibTests/Oracle"); import distill_plus_converter as d; print(d._speaker_turns("  ```\nUser: hidden\n```\nUser: after"))'
// For the structuredAtoms cases use d._structured_atoms(...), which returns (atoms, unsupported).


// Oracle: d._speaker_turns("  ```\nUser: hidden\n```\nUser: after")
//   -> [0: user start 23, end 34, first_line_end 34, body_start 29]
// The indented backtick opener fences 'User: hidden'. The closer at column 0 has the
// same marker, so it ends the fence, and 'User: after' is the only turn.
@Test func fenceMarkerSpeakerTurnsSpaceIndentedBacktick() {
    let turns = speakerTurns("  ```\nUser: hidden\n```\nUser: after")
    #expect(turnLabels(turns) == ["23-34/34/29:user"])
}

// Oracle: d._speaker_turns("\t~~~\nUser: hidden\n  ~~~\nUser: after")
//   -> [0: user start 24, end 35, first_line_end 35, body_start 30]
// A tab-indented tilde opener with a two-space closer. Both lines carry the tilde
// marker, so the closer ends the fence.
@Test func fenceMarkerSpeakerTurnsTabIndentedTilde() {
    let turns = speakerTurns("\t~~~\nUser: hidden\n  ~~~\nUser: after")
    #expect(turnLabels(turns) == ["24-35/35/30:user"])
}

// Oracle: d._speaker_turns("  ```\n  ~~~\nUser: hidden\n   ```\nUser: after")
//   -> [0: user start 32, end 43, first_line_end 43, body_start 38]
// Inside the backtick fence, the indented tilde line is a mismatched marker: it neither
// opens nor closes. The three-space backtick line is the true closer.
@Test func fenceMarkerSpeakerTurnsIndentedMismatchThenCloser() {
    let turns = speakerTurns("  ```\n  ~~~\nUser: hidden\n   ```\nUser: after")
    #expect(turnLabels(turns) == ["32-43/43/38:user"])
}

// Oracle: d._speaker_turns("```\nUser: hidden\n```\nUser: after")
//   -> [0: user start 21, end 32, first_line_end 32, body_start 27]
// Unindented control: the same shape with no indentation.
@Test func fenceMarkerSpeakerTurnsUnindentedControl() {
    let turns = speakerTurns("```\nUser: hidden\n```\nUser: after")
    #expect(turnLabels(turns) == ["21-32/32/27:user"])
}

// Oracle: d._structured_atoms("  ```\ncode\n```\nAfter note.")
//   -> [0: fenced-code 0..15 '  ```\ncode\n```\n'; 1: paragraph 15..26 'After note.'], unsupported []
// The indented backtick opener and the column-0 closer share the backtick marker.
@Test func fenceMarkerStructuredAtomsSpaceIndentedBacktick() {
    let (atoms, unsupported) = structuredAtoms("  ```\ncode\n```\nAfter note.")
    #expect(spanLabels(atoms) == ["0-15:fenced-code", "15-26:paragraph"])
    #expect(atoms.map(\.text) == ["  ```\ncode\n```\n", "After note."])
    #expect(unsupported.isEmpty)
}

// Oracle: d._structured_atoms("\t~~~\ncode\n  ~~~\nAfter note.")
//   -> [0: fenced-code 0..16 '\t~~~\ncode\n  ~~~\n'; 1: paragraph 16..27 'After note.'], unsupported []
// The tab-indented tilde opener and the two-space closer share the tilde marker.
@Test func fenceMarkerStructuredAtomsTabIndentedTilde() {
    let (atoms, unsupported) = structuredAtoms("\t~~~\ncode\n  ~~~\nAfter note.")
    #expect(spanLabels(atoms) == ["0-16:fenced-code", "16-27:paragraph"])
    #expect(atoms.map(\.text) == ["\t~~~\ncode\n  ~~~\n", "After note."])
    #expect(unsupported.isEmpty)
}

// Oracle: d._structured_atoms("  ```\n  ~~~\ncode\n   ```\nAfter note.")
//   -> [0: fenced-code 0..24 '  ```\n  ~~~\ncode\n   ```\n'; 1: paragraph 24..35 'After note.'], unsupported []
// The indented tilde line is a mismatched marker inside the backtick fence and does not
// close it. The three-space backtick line is the true closer.
@Test func fenceMarkerStructuredAtomsIndentedMismatchThenCloser() {
    let (atoms, unsupported) = structuredAtoms("  ```\n  ~~~\ncode\n   ```\nAfter note.")
    #expect(spanLabels(atoms) == ["0-24:fenced-code", "24-35:paragraph"])
    #expect(atoms.map(\.text) == ["  ```\n  ~~~\ncode\n   ```\n", "After note."])
    #expect(unsupported.isEmpty)
}

// Oracle: d._structured_atoms("```\ncode\n```\nAfter note.")
//   -> [0: fenced-code 0..13 '```\ncode\n```\n'; 1: paragraph 13..24 'After note.'], unsupported []
// Unindented control: the same shape with no indentation.
@Test func fenceMarkerStructuredAtomsUnindentedControl() {
    let (atoms, unsupported) = structuredAtoms("```\ncode\n```\nAfter note.")
    #expect(spanLabels(atoms) == ["0-13:fenced-code", "13-24:paragraph"])
    #expect(atoms.map(\.text) == ["```\ncode\n```\n", "After note."])
    #expect(unsupported.isEmpty)
}
