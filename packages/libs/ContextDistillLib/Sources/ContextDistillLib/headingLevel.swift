// Intent-atom layer (distill_plus_converter.py): heading level of a visible line.

import Foundation

/// Matches HEADING_LEAD keyword pattern (case-insensitive).
///
/// Pattern from record_shape_classifier.py:
/// ``^\s*(?:chapter|section|part|act|scene|title|book summary)\b``
private func matchHeadingLeadAtom(_ line: String) -> Bool {
    let sc = Array(line.unicodeScalars)
    let n = sc.count
    var i = 0
    while i < n && isPythonWhitespace(sc[i]) { i += 1 }
    var remaining: [Unicode.Scalar] = []
    for j in i ..< n {
        remaining.append(sc[j].value >= 0x41 && sc[j].value <= 0x5A
            ? Unicode.Scalar(sc[j].value + 0x20)!
            : sc[j])
    }
    for kw in ["chapter", "section", "part", "act", "scene", "title", "book summary"] {
        let kwSc = Array(kw.unicodeScalars)
        let kwLen = kwSc.count
        guard remaining.count >= kwLen else { continue }
        guard remaining[0 ..< kwLen].elementsEqual(kwSc) else { continue }
        // \b: next character must be non-word or end-of-string
        if kwLen == remaining.count { return true }
        if !isPythonWordChar(remaining[kwLen]) { return true }
    }
    return false
}

// MARK: - headingLevel

/// Returns the heading level of `visible` (1-6 Markdown #, 7 bold heading,
/// 1 keyword heading), or `nil` when not a heading.
///
/// Mirrors Python's ``_heading_level``.
func headingLevel(_ visible: String) -> Int? {
    let sc = Array(visible.unicodeScalars)
    // MARKDOWN_HEADING_RE: ^(?P<marks>#{1,6})\s+\S
    let md = markdownHeadingREFinditer(sc)
    if !md.isEmpty, let marks = md[0].groups[0] {
        return marks.unicodeScalars.count
    }
    // BOLD_HEADING_RE: ^\s*\*\*[^*\n]{1,120}\*\*\s*:?[ \t]*$
    if !boldHeadingREFinditer(sc).isEmpty { return 7 }
    // HEADING_LEAD keyword match
    if matchHeadingLeadAtom(visible) { return 1 }
    return nil
}
