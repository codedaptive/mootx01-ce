import Foundation

public extension FactSourceChunker {
    /// Materialize only the next bounded original-body slice. Cursor units are
    /// explicit on the wire; no array of the entire body or all chunks is built.
    static func next(
        originalSource: String, start: Int, startUTF8Byte: Int,
        maximumCharacters: Int
    ) -> FactSourceChunk? {
        guard maximumCharacters > 0, start >= 0, startUTF8Byte >= 0 else { return nil }
        let bytes = originalSource.utf8
        guard startUTF8Byte < bytes.count,
              let byteIndex = bytes.index(bytes.startIndex, offsetBy: startUTF8Byte,
                                          limitedBy: bytes.endIndex),
              let begin = byteIndex.samePosition(in: originalSource.unicodeScalars)
        else { return nil }
        let scalars = originalSource.unicodeScalars
        var end = begin
        var count = 0
        var boundary: (String.UnicodeScalarView.Index, Int)?
        var wordBoundary: (String.UnicodeScalarView.Index, Int)?
        while end < scalars.endIndex, count < maximumCharacters {
            let value = scalars[end]
            end = scalars.index(after: end)
            count += 1
            if value.properties.isWhitespace { wordBoundary = (end, count) }
            if count >= maximumCharacters / 2, value == "\n" {
                boundary = (end, count)
            }
        }
        if end < scalars.endIndex, let boundary = boundary ?? wordBoundary { (end, count) = boundary }
        let text = String(scalars[begin..<end])
        return FactSourceChunk(text: text, span: FactSourceSpan(
            start: start, end: start + count, startUTF8Byte: startUTF8Byte,
            endUTF8Byte: startUTF8Byte + text.utf8.count))
    }
}
