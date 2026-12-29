// Intent-atom layer (distill_plus_converter.py): any speaker-tag line.

import Foundation

// MARK: - matchTagLineAtom

/// Matches the content-only TAG_LINE grammar at the start of `line`.
///
/// Pattern (record_shape_classifier.py):
/// ``^\s*([A-Za-z][A-Za-z0-9_ -]{0,23}):\s*(.*)$``
///
/// Returns `(casefolded_speaker, bodyOffset)` where `bodyOffset` is the
/// code-point index within `line` where group(2) starts.
func matchAnyTagLineAtom(_ line: String) -> (speaker: String, bodyOffset: Int)? {
    let sc = Array(line.unicodeScalars)
    let n = sc.count
    var i = 0
    while i < n && isPythonWhitespace(sc[i]) { i += 1 }
    guard i < n, isASCIIAlpha(sc[i].value) else { return nil }
    let tagStart = i
    i += 1
    var tagLen = 0
    while i < n && tagLen < 23 {
        let v = sc[i].value
        if isASCIIAlnum(v) || v == 0x5F /* _ */ || v == 0x20 /* space */ || v == 0x2D /* - */ {
            i += 1; tagLen += 1
        } else {
            break
        }
    }
    guard i < n && sc[i].value == 0x3A else { return nil }
    let tagEnd = i
    i += 1
    while i < n && isPythonWhitespace(sc[i]) { i += 1 }
    // TAG_LINE ends with (.*)$ without DOTALL: a body may contain an LF only
    // as the final scalar, where Python's $ also matches before that final LF.
    if let newline = sc[i...].firstIndex(of: "\n"), newline != n - 1 { return nil }
    let rawTag = scalarsToString(sc, tagStart ..< tagEnd)
    let tag = String(String.UnicodeScalarView(pyCasefold(pyStrip(Array(rawTag.unicodeScalars)))))
    return (tag, i)
}
