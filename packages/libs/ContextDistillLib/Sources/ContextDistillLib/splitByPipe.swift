// Shape-classifier scanner (record_shape_classifier.py): the pipe split.

import Foundation

// MARK: - Pipe split
// Python: re.split(r"\s+\|\s+", content)
//
// A bare '|' without surrounding whitespace is NOT a separator.
// The split returns all segments including the leading and trailing portions.

/// Splits `content` at every occurrence of `\s+\|\s+`.
///
/// Mirrors `re.split(r"\s+\|\s+", content)` in record_shape_classifier.py.
func splitByPipe(_ content: String) -> [String] {
    let v = content.unicodeScalars
    var parts: [String] = []
    var partStart = v.startIndex
    var i = v.startIndex

    while i < v.endIndex {
        guard v[i].value == 0x7C /* | */ else { i = v.index(after: i); continue }

        // Need at least one \s immediately before '|' (within the current part)
        guard i > partStart else { i = v.index(after: i); continue }
        let prevIdx = v.index(before: i)
        guard isPythonWhitespace(v[prevIdx]) else { i = v.index(after: i); continue }

        let nextIdx = v.index(after: i)
        guard nextIdx < v.endIndex && isPythonWhitespace(v[nextIdx]) else { i = v.index(after: i); continue }

        var sepStart = i
        while sepStart > partStart {
            let prev = v.index(before: sepStart)
            if isPythonWhitespace(v[prev]) { sepStart = prev } else { break }
        }

        var sepEnd = nextIdx
        while sepEnd < v.endIndex && isPythonWhitespace(v[sepEnd]) { sepEnd = v.index(after: sepEnd) }

        parts.append(String(v[partStart..<sepStart]))
        partStart = sepEnd
        i = sepEnd
    }

    parts.append(String(v[partStart...]))
    return parts
}
