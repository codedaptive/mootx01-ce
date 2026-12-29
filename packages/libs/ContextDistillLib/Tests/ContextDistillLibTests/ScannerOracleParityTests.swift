// ScannerOracleParityTests.swift
// Oracle-parity tests for hand-written scanners, one test per oracle vector.
//
// Authority: Tests/ContextDistillLibTests/Oracle/distill_plus_converter.py. Each expected
// span is the output of the named oracle regex under `finditer` (run with `python3 -I`).
// Spans are code-point offsets with an exclusive end. MatchResult carries start, end and
// capturing groups only, so group 0 is never compared.
//
// Unicode \b: Python's \b is defined over \w, and \w includes non-ASCII letters such as
// "é". Between "é" and an ASCII letter, digit or underscore there is no word boundary.

import Testing
@testable import ContextDistillLib

@Test func r30InlineNumberedStartOfStringControl() {
    let result = inlineNumberedREFinditer(Array("1. foo".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 3]])
    #expect(result.map(\.groups) == [["1. "]])
}

@Test func r34TurnFillerPerfectWithPeriodIsAFillerControl() {
    let result = turnFillerREFinditer(Array("Perfect.".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 8]])
}

// MARK: - INLINE_NUMBERED_RE
// Oracle: (?:^|\s)(?P<marker>\d+[.)]\s+)
// The (?:^|\s) prefix can be matched by the \s alternative at position 0, which
// consumes the leading whitespace and places the marker after it.

/// Oracle: " 1. foo" gives (0, 4) with marker "1. ".
@Test("INLINE_NUMBERED_RE matches a marker after leading whitespace at position 0")
func inlineNumbered_leadingWhitespaceMarker() {
    let result = inlineNumberedREFinditer(Array(" 1. foo".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 4]])
    #expect(result.map(\.groups) == [["1. "]])
}

/// Oracle: " 1. a 2. b 3. c" gives (0, 4), (5, 9) and (10, 14) with markers "1. ", "2. ", "3. ".
@Test("INLINE_NUMBERED_RE finds three markers in a line with leading whitespace")
func inlineNumbered_threeMarkersLeadingWhitespace() {
    let result = inlineNumberedREFinditer(Array(" 1. a 2. b 3. c".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 4], [5, 9], [10, 14]])
    #expect(result.map(\.groups) == [["1. "], ["2. "], ["3. "]])
}

// MARK: - TURN_FILLER_RE
// Oracle: ^\s*(?:acknowledged|noted|received|ok(?:ay)?|sure|thanks|thank you|got it|
//         understood|sounds good|great|perfect|exactly|absolutely|
//         you(?:'re| are) welcome)[.!\s]*$   (re.IGNORECASE)
// The alternation contains "perfect" and not "perfectly". After "perfect" matches the
// prefix, the "ly" fails the [.!\s]*$ tail, and no other alternative matches.

/// Oracle: "perfectly" gives no match.
@Test("TURN_FILLER_RE does not match 'perfectly'")
func turnFiller_perfectlyIsNotAFiller() {
    let result = turnFillerREFinditer(Array("perfectly".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

/// Oracle: "Perfectly." gives no match. The trailing period does not rescue the "ly".
@Test("TURN_FILLER_RE does not match 'Perfectly.'")
func turnFiller_perfectlyWithPeriodIsNotAFiller() {
    let result = turnFillerREFinditer(Array("Perfectly.".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

/// Oracle: "perfect" gives (0, 7). Positive control for the alternation.
@Test("TURN_FILLER_RE matches 'perfect' (positive control)")
func turnFiller_perfectMatches() {
    let result = turnFillerREFinditer(Array("perfect".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 7]])
}

// MARK: - TABLE_SEPARATOR_RE
// Oracle: ^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?\s*$
// Every cell needs at least three dashes. A cell with two dashes ends the match.

/// Oracle: "|---|--|---" gives no match because the middle cell has two dashes.
@Test("TABLE_SEPARATOR_RE rejects a two-dash middle cell in '|---|--|---'")
func tableSeparator_twoDashMiddleCellRejected() {
    let result = tableSeparatorREFinditer(Array("|---|--|---".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

/// Oracle: "|---|--|---|" gives no match, for the same reason as above.
@Test("TABLE_SEPARATOR_RE rejects a two-dash middle cell in '|---|--|---|'")
func tableSeparator_twoDashMiddleCellRejectedTrailingPipe() {
    let result = tableSeparatorREFinditer(Array("|---|--|---|".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

/// Oracle: "|---|---|" gives (0, 9). Positive control.
@Test("TABLE_SEPARATOR_RE matches '|---|---|' (positive control)")
func tableSeparator_pipedTwoCellsMatches() {
    let result = tableSeparatorREFinditer(Array("|---|---|".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 9]])
}

/// Oracle: "---|---" gives (0, 7). Positive control for a separator with no edge pipes.
@Test("TABLE_SEPARATOR_RE matches '---|---' without edge pipes (positive control)")
func tableSeparator_noEdgePipesMatches() {
    let result = tableSeparatorREFinditer(Array("---|---".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 7]])
}

/// Oracle: " | :---: | --- |" gives (0, 16). Positive control for alignment colons and padding.
@Test("TABLE_SEPARATOR_RE matches ' | :---: | --- |' with alignment colons (positive control)")
func tableSeparator_alignmentColonsMatches() {
    let result = tableSeparatorREFinditer(Array(" | :---: | --- |".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 16]])
}

// MARK: - Unicode \b in DATE_RE and the marker patterns

// Oracle DATE_RE:
//   \b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b
/// Oracle: "é2024 ok 2024" gives only (9, 13). The "2024" at index 1 follows "é", a \w.
@Test("DATE_RE does not match a year that directly follows a non-ASCII letter")
func dateRE_yearAfterNonASCIILetter() {
    let result = dateREFinditer(Array("é2024 ok 2024".unicodeScalars))
    #expect(scannerSpans(result) == [[9, 13]])
}

// Oracle REVISION_MARKER_RE (re.IGNORECASE):
//   \b(?:revised|updated|final)\s+(?:chapter\s+)?(?:outline|draft|plan|version)\b
/// Oracle: "érevised draft" gives no match. The \b before "r" fails because "é" is a \w.
@Test("REVISION_MARKER_RE does not match 'revised draft' directly after a non-ASCII letter")
func revisionMarkerRE_nonASCIILetterBefore() {
    let result = revisionMarkerREFinditer(Array("érevised draft".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

// Oracle INITIAL_DRAFT_MARKER_RE (re.IGNORECASE):
//   \b(?:first|initial|original)\s+(?:chapter\s+)?(?:outline|draft|plan|version)\b
/// Oracle: "éfirst draft" gives no match, for the same reason as REVISION_MARKER_RE.
@Test("INITIAL_DRAFT_MARKER_RE does not match 'first draft' directly after a non-ASCII letter")
func initialDraftMarkerRE_nonASCIILetterBefore() {
    let result = initialDraftMarkerREFinditer(Array("éfirst draft".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

// Oracle OPERATIVE_RE (re.IGNORECASE), anchored at ^:
//   ^\s*(?:please\s+)?(?:amend|...|explain|...)\b
/// Oracle: "explainé this" gives no match. The \b after "explain" fails because "é" is a \w.
@Test("OPERATIVE_RE does not match 'explain' directly before a non-ASCII letter")
func operativeRE_nonASCIILetterAfter() {
    let result = operativeREFinditer(Array("explainé this".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

// Oracle POLARITY_ONLY_RE (re.IGNORECASE), anchored at ^ and $:
//   ^\s*(?:yes|no)\b[.!?\s]*$
/// Oracle: "yesé" gives no match. The \b after "yes" fails because "é" is a \w.
@Test("POLARITY_ONLY_RE does not match 'yes' directly before a non-ASCII letter")
func polarityOnlyRE_nonASCIILetterAfter() {
    let result = polarityOnlyREFinditer(Array("yesé".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

/// Oracle: "yes\x1c" gives (0, 4). Python's \s includes U+001C, and the \b holds because
/// U+001C is not a \w character. This vector depends on the whitespace set.
@Test("POLARITY_ONLY_RE accepts U+001C as \\s after 'yes'")
func polarityOnlyRE_fileSeparatorIsWhitespace() {
    let result = polarityOnlyREFinditer(Array("yes\u{1C}".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 4]])
}

// Oracle TRANSFORM_FOLLOWUP_RE (re.IGNORECASE), two alternatives:
//   \b(?:adapt|convert|make|port|rewrite|translate|turn)\b[^\n]{0,120}
//       \b(?:answer|code|example|function|it|that|this)\b
//   | \b(?:answer|code|example|function|it|that|this)\b[^\n]{0,120}
//       \b(?:adapt|convert|make|port|rewrite|translate|turn)\b
/// Oracle: "éturn this" gives no match. "é" blocks the \b before "turn", and the
/// noun-first alternative finds no verb after "this".
@Test("TRANSFORM_FOLLOWUP_RE does not match 'turn' directly after a non-ASCII letter")
func transformFollowupRE_nonASCIILetterBeforeVerb() {
    let result = transformFollowupREFinditer(Array("éturn this".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

/// Oracle: "éthis turn" gives no match. "é" blocks the \b before "this" in the noun-first alternative.
@Test("TRANSFORM_FOLLOWUP_RE does not match 'this' directly after a non-ASCII letter")
func transformFollowupRE_nonASCIILetterBeforeNoun() {
    let result = transformFollowupREFinditer(Array("éthis turn".unicodeScalars))
    #expect(scannerSpans(result) == [])
}

/// Oracle: "turn this" gives (0, 9). Positive control.
@Test("TRANSFORM_FOLLOWUP_RE matches 'turn this' (positive control)")
func transformFollowupRE_turnThisMatches() {
    let result = transformFollowupREFinditer(Array("turn this".unicodeScalars))
    #expect(scannerSpans(result) == [[0, 9]])
}
