// Intent-span selection layer (distill_plus_converter.py): attributed-prose rendering of peer dialogue.

import Foundation

// MARK: - renderPeerAttributedProse

/// Renders selected named-peer turns as one attributed prose stream.
///
/// Mirrors v23.2 `render_peer_attributed_prose` without a regex engine. The
/// selected evidence and its source spans do not change; only presentation
/// topology changes from `Name: body` lines to `Name said: “body”` clauses.
func renderPeerAttributedProse(_ text: String) -> String {
    let lines = pySplitlines(Array(text.unicodeScalars))

    return lines.compactMap { rawLine -> String? in
        let line = pyStrip(rawLine)
        guard !line.isEmpty else { return nil }

        // Python pattern: ^([A-Za-z][A-Za-z ._-]{0,31}):\s*(.*)$
        var cursor = 0
        guard isASCIIAlpha(line[cursor].value) else {
            return scalarsToString(line)
        }
        cursor += 1
        var tailCount = 0
        while cursor < line.count && tailCount < 31 {
            let value = line[cursor].value
            let allowed = isASCIIAlpha(value) || value == 0x20
                || value == 0x2E || value == 0x5F || value == 0x2D
            if !allowed { break }
            cursor += 1
            tailCount += 1
        }
        guard cursor < line.count, line[cursor].value == 0x3A else {
            return scalarsToString(line)
        }

        let speaker = scalarsToString(Array(line[0 ..< cursor]))
        cursor += 1
        while cursor < line.count && isPythonWhitespace(line[cursor]) { cursor += 1 }
        let body = scalarsToString(Array(line[cursor...]))
        return "\(speaker) said: “\(body)”"
    }.joined(separator: " ")
}
