import Foundation
import CryptoKit

/// Exact speaker header and short evidence ranges in the original source.
public struct SourceAttributionProof: Codable, Equatable, Sendable {
    public let speaker: String
    public let headerSpan: FactSourceSpan
    public let evidenceSpan: FactSourceSpan
    public let sourceDigest: String

    public init(speaker: String, headerSpan: FactSourceSpan, evidenceSpan: FactSourceSpan, sourceDigest: String) {
        self.speaker = speaker; self.headerSpan = headerSpan
        self.evidenceSpan = evidenceSpan; self.sourceDigest = sourceDigest
    }

    public static func createInChunk(source: String, quote: String, speaker: String,
                                    sourceDigest: String, chunkSpan: FactSourceSpan) -> Self? {
        guard !quote.isEmpty, quote.unicodeScalars.count <= 600,
              chunkSpan.start >= 0, chunkSpan.end >= chunkSpan.start,
              chunkSpan.startUTF8Byte >= 0, chunkSpan.endUTF8Byte >= chunkSpan.startUTF8Byte,
              chunkSpan.end - chunkSpan.start == source.unicodeScalars.count,
              chunkSpan.endUTF8Byte - chunkSpan.startUTF8Byte == source.utf8.count,
              sourceDigest.utf8.count == 64,
              sourceDigest.utf8.allSatisfy({ (48...57).contains($0) || (65...70).contains($0) || (97...102).contains($0) }) else { return nil }
        var hits: [Range<String.Index>] = []
        var begin = source.startIndex
        // `.literal`: the quote is matched by its exact code units, as Rust's
        // `match_indices` matches bytes, never under canonical equivalence
        // (a received quote is compared as bytes).
        while begin < source.endIndex, let match = source.range(of: quote, options: .literal, range: begin..<source.endIndex) {
            hits.append(match); begin = match.upperBound
        }
        guard hits.count == 1, let quoteRange = hits.first else { return nil }
        let start = source[..<quoteRange.lowerBound].utf8.count
        let end = source[..<quoteRange.upperBound].utf8.count
        let headers = literalHeaders(source)
        let bytes = Array(source.utf8)
        let enclosed = headers.filter { $0.0 > start && $0.0 < end }
        let header: (Int, String, Int)
        if enclosed.isEmpty {
            guard let governing = headers.last(where: { $0.0 <= start }) else { return nil }
            header = governing
        } else {
            guard enclosed.count == 1, start == 0 || bytes[start - 1] == 10 else { return nil }
            header = enclosed[0]
            guard governingDatePrefix(String(decoding: bytes[start..<header.0], as: UTF8.self)),
                  header.2 < end,
                  !String(decoding: bytes[header.2..<end], as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return nil }
        }
        // The header label and the (possibly received) speaker compare as
        // UTF-8 bytes, as in Rust.
        guard header.1.utf8.elementsEqual(speaker.utf8) else { return nil }
        func span(_ a: Int, _ b: Int) -> FactSourceSpan {
            FactSourceSpan(start: chunkSpan.start + String(decoding: bytes[..<a], as: UTF8.self).unicodeScalars.count,
                end: chunkSpan.start + String(decoding: bytes[..<b], as: UTF8.self).unicodeScalars.count,
                startUTF8Byte: chunkSpan.startUTF8Byte + a, endUTF8Byte: chunkSpan.startUTF8Byte + b)
        }
        return Self(speaker: speaker, headerSpan: span(header.0, header.2),
            evidenceSpan: span(start, end), sourceDigest: sourceDigest)
    }

    public func validatesSource(_ source: String, subject: String, evidence: String) -> Bool {
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        return validatesChunk(source, subject: subject, evidence: evidence, digest: digest,
            span: FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count))
    }

    public func validatesChunk(_ source: String, subject: String, evidence: String,
                               digest: String, span: FactSourceSpan) -> Bool {
        guard sourceDigest == digest, sourceDigest.utf8.count == 64,
              sourceDigest.utf8.allSatisfy({ (48...57).contains($0) || (65...70).contains($0) || (97...102).contains($0) }),
              // Blank means only Unicode White_Space, as Rust's `trim()`:
              // a subject of spaces is refused in both ports.
              !subject.unicodeScalars.allSatisfy(\.properties.isWhitespace), evidence.unicodeScalars.count <= 600,
              let expected = Self.createInChunk(source: source, quote: evidence, speaker: speaker,
                  sourceDigest: digest, chunkSpan: span) else { return false }
        // `==` plus the bytes of both strings: a received speaker or digest
        // that is only canonically equivalent to the expected one is not the
        // same proof, as in Rust.
        return self == expected && speaker.utf8.elementsEqual(expected.speaker.utf8)
            && sourceDigest.utf8.elementsEqual(expected.sourceDigest.utf8)
    }

    public func validatesFact(_ source: String, subject: String, object: String, evidence: String,
                              attribution: String?) -> Bool {
        // Tokens, the subject, the object and the attribution are received
        // text: they compare as UTF-8 bytes, as Rust's `HashSet<String>` and
        // `==` do, never under canonical equivalence.
        let evidenceTokens = Self.groundingTokens(evidence)
        return validatesSource(source, subject: subject, evidence: evidence) &&
            (Self.groundingTokens(subject).isSubset(of: evidenceTokens) || subject.utf8.elementsEqual(speaker.utf8)) &&
            Self.groundingTokens(object).isSubset(of: evidenceTokens)
            && (attribution.map { $0.utf8.elementsEqual(speaker.utf8) } ?? true)
    }

    // Only the exact immediate ISO Date line is admissible inside the evidence.
    private static func governingDatePrefix(_ prefix: String) -> Bool {
        var bytes = Array(prefix.utf8)
        guard bytes.last == 10 else { return false }; bytes.removeLast()
        if bytes.last == 13 { bytes.removeLast() }
        let label = Array("Date: ".utf8)
        guard bytes.starts(with: label) else { return false }
        let date = Array(bytes.dropFirst(label.count))
        guard date.count == 10, date[4] == 45, date[7] == 45,
              date.enumerated().allSatisfy({ $0.offset == 4 || $0.offset == 7 || (48...57).contains($0.element) }) else { return false }
        let month = Int(date[5] - 48) * 10 + Int(date[6] - 48)
        let day = Int(date[8] - 48) * 10 + Int(date[9] - 48)
        return (1...12).contains(month) && (1...31).contains(day)
    }

    private static func literalHeaders(_ source: String) -> [(Int, String, Int)] {
        let excluded = ["date", "context", "attribution", "time", "fecha", "datum", "recommendations", "suggestions", "options", "recommendation", "recomendaciones", "sugerencias", "recommandations", "empfehlungen", "vorschläge"]
        var found: [(Int, String, Int)] = []; var offset = 0
        for line in source.components(separatedBy: "\n") {
            // The colon is found by Unicode scalar, as Rust's `split_once(':')`
            // finds it: a `Character` search misses `:` followed by a
            // combining mark, which joins it into one Character.
            if let colon = line.unicodeScalars.firstIndex(of: ":") {
                // French typography permits a space or NBSP immediately before
                // the colon. Preserve the actual header bytes in the proof.
                var label = String(line.unicodeScalars[..<colon])
                while let last = label.unicodeScalars.last, last == " " || last == "\u{00a0}" { label.unicodeScalars.removeLast() }
                if !label.isEmpty, label == label.trimmingCharacters(in: .whitespacesAndNewlines),
                   label.utf8.count <= 80, label.split(whereSeparator: { $0.isWhitespace }).count <= 4,
                   label.unicodeScalars.allSatisfy({ $0.properties.isAlphabetic || $0 == " " || $0 == "-" || $0 == "_" }),
                   !excluded.contains(label.lowercased()) {
                    found.append((offset, label, offset + String(line.unicodeScalars[...colon]).utf8.count))
                }
            }
            offset += line.utf8.count + 1
        }
        return found
    }
}
