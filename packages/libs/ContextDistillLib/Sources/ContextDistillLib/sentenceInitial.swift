// Intent-span selection layer (distill_plus_converter.py): sentence-initial position test.

import Foundation

// MARK: - sentenceInitial

/// Returns `true` when position `start` in `scalars` is sentence-initial.
///
/// "Sentence-initial" means there is no preceding non-whitespace non-punctuation
/// character on the same text segment (before the position).
///
/// Mirrors Python's ``_sentence_initial``.
public func sentenceInitial(scalars: [Unicode.Scalar], start: Int) -> Bool {
    // Python: source[cursor] in "-*>•([{\"'" → skip (treated as punctuation, not content).
    // Python: source[cursor] == "\n" → True (line start is sentence initial).
    let skipPunct: Set<UInt32> = [
        0x2D,  // -
        0x2A,  // *
        0x3E,  // >
        0x2022, // •
        0x28,  // (
        0x5B,  // [
        0x7B,  // {
        0x22,  // "
        0x27,  // '
    ]
    var cursor = start - 1
    while cursor >= 0 {
        let v = scalars[cursor].value
        if v == 0x0A { return true }  // newline
        // Python: source[cursor].isspace(). isPythonWhitespace is the same set of scalars.
        if isPythonWhitespace(scalars[cursor]) { cursor -= 1; continue }
        if skipPunct.contains(v) { cursor -= 1; continue }
        break
    }
    // cursor < 0 means start of text (sentence initial).
    // cursor >= 0: check if the char is a sentence-ending punctuation.
    if cursor < 0 { return true }
    let v = scalars[cursor].value
    return v == 0x2E || v == 0x21 || v == 0x3F || v == 0x0A
}
