import Foundation

/// Deterministic source-exact chunking for model context limits. Adjacent
/// chunks overlap by up to the grounding evidence limit so a supported quote
/// is not lost merely because it crosses a model-input boundary.
public enum FactSourceChunker {
    public static func chunks(
        originalSource: String,
        maximumCharacters: Int,
        overlapCharacters: Int = FactGroundingValidator.maximumEvidenceCharacters
    ) -> [FactSourceChunk] {
        guard maximumCharacters > 0, !originalSource.isEmpty else { return [] }
        let scalars = Array(originalSource.unicodeScalars)
        let overlap = min(max(overlapCharacters, 0), max(maximumCharacters - 1, 0))
        var byteOffsets = [Int](repeating: 0, count: scalars.count + 1)
        for index in scalars.indices {
            byteOffsets[index + 1] = byteOffsets[index] + String(scalars[index]).utf8.count
        }

        var result: [FactSourceChunk] = []
        var start = 0
        while start < scalars.count {
            let end = min(start + maximumCharacters, scalars.count)
            result.append(FactSourceChunk(
                text: String(String.UnicodeScalarView(scalars[start..<end])),
                span: FactSourceSpan(
                    start: start, end: end,
                    startUTF8Byte: byteOffsets[start], endUTF8Byte: byteOffsets[end])))
            guard end < scalars.count else { break }
            start = end - overlap
        }
        return result
    }
}
