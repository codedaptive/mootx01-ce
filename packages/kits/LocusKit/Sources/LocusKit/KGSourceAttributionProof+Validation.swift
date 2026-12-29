import Foundation
import CryptoKit

extension KGSourceAttributionProof {
    public func validatesSource(_ source: String, subject: String, evidence: String) -> Bool {
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        return validatesChunk(source, subject: subject, evidence: evidence, digest: digest,
            span: KGSourceAttributionSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count))
    }

    public func validatesChunk(_ source: String, subject: String, evidence: String,
                               digest: String, span: KGSourceAttributionSpan) -> Bool {
        guard sourceDigest == digest, sourceDigest.utf8.count == 64,
              sourceDigest.utf8.allSatisfy({ (48...57).contains($0) || (65...70).contains($0) || (97...102).contains($0) }),
              // Blank means only Unicode White_Space, matching Rust's `trim()` so both ports agree.
              !subject.unicodeScalars.allSatisfy(\.properties.isWhitespace), evidence.unicodeScalars.count <= 600,
              let expected = Self.createInChunk(source: source, quote: evidence, speaker: speaker,
                  sourceDigest: digest, chunkSpan: span) else { return false }
        // `==` plus the bytes of both strings: a received speaker or digest
        // that is only canonically equivalent to the expected one is not the
        // same proof, which matches the Rust port's byte comparison.
        return self == expected && speaker.utf8.elementsEqual(expected.speaker.utf8)
            && sourceDigest.utf8.elementsEqual(expected.sourceDigest.utf8)
    }

    public func validatesFact(_ source: String, subject: String, object: String, evidence: String,
                              attribution: String?) -> Bool {
        // Tokens, the subject, the object and the attribution are received
        // text: they compare as UTF-8 bytes, never under canonical equivalence,
        // as the Rust port does. `Estate.queryFacts` checks stored facts here,
        // rows the receiver may have written from a peer, so this must agree
        // with the receiver's proof or an accepted fact is hidden from a query.
        let evidenceTokens = Self.groundingTokens(evidence)
        return validatesSource(source, subject: subject, evidence: evidence) &&
            (Self.groundingTokens(subject).isSubset(of: evidenceTokens) || subject.utf8.elementsEqual(speaker.utf8)) &&
            // A White_Space-only object is refused, matching Rust's `trim()` so both ports agree.
            !object.unicodeScalars.allSatisfy(\.properties.isWhitespace) &&
            Self.groundingTokens(object).isSubset(of: evidenceTokens)
            && (attribution.map { $0.utf8.elementsEqual(speaker.utf8) } ?? true)
    }
}
