import CryptoKit
import Foundation
import Testing
import FactExtractionKitProviders
@testable import FactExtractionKit

@Suite("Source attribution proof")
struct SourceAttributionProofTests {
    /// One token definition in both ports: the
    /// shared fixture. Rust twin: `grounding_tokens_conformance`.
    @Test func groundingTokensMatchTheSharedFixture() throws {
        struct Fixture: Decodable { struct Case: Decodable { let text: String; let tokens: [String] }; let cases: [Case] }
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/grounding_tokens_v1.json")
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
        #expect(fixture.cases.count == 10)
        for c in fixture.cases {
            #expect(SourceAttributionProof.groundingTokens(c.text) == Set(c.tokens.map { Array($0.utf8) }), "\(c.text)")
        }
    }

    /// A blank subject (Unicode White_Space only) is refused, as Rust's
    /// `trim().is_empty()` refuses it.
    @Test func aBlankSubjectIsRefused() throws {
        let quote = "Je pr\u{E9}f\u{E8}re le th\u{E9}."
        let source = "Z\u{E9}lie : " + quote
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let span = FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)
        let proof = try #require(SourceAttributionProof.createInChunk(source: source, quote: quote, speaker: "Z\u{E9}lie",
            sourceDigest: digest, chunkSpan: span))
        for blank in [" ", "\u{3000}", "\t \u{00A0}"] {
            #expect(!proof.validatesSource(source, subject: blank, evidence: quote), "\(Array(blank.unicodeScalars))")
            #expect(!proof.validatesFact(source, subject: blank, object: "th\u{E9}", evidence: quote, attribution: nil))
        }
    }

    /// A colon followed by a combining mark ends the header, as Rust's
    /// `split_once(':')` finds it. A `Character` search sees `:` + U+0301 as one
    /// Character that is not `:` (asserted below) and finds no header.
    /// Rust twin: `source_attribution::tests::a_colon_before_a_combining_mark_ends_the_header`.
    @Test func aColonBeforeACombiningMarkEndsTheHeader() throws {
        let source = "Alice:\u{301} hello world"
        #expect(source.firstIndex(of: ":") == nil)
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let span = FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)
        let proof = try #require(SourceAttributionProof.createInChunk(source: source, quote: "hello world", speaker: "Alice",
            sourceDigest: digest, chunkSpan: span))
        #expect(proof.headerSpan.startUTF8Byte == 0 && proof.headerSpan.endUTF8Byte == 6)
        #expect(proof.evidenceSpan.startUTF8Byte == 9 && proof.evidenceSpan.endUTF8Byte == 20)
        #expect(proof.validatesFact(source, subject: "Alice", object: "hello", evidence: "hello world", attribution: "Alice"))
    }

    /// The quote is found by its exact scalars (`.literal`), as Rust's
    /// `match_indices` finds bytes: a quote spelled NFD is not found in an NFC
    /// source.
    @Test func theQuoteIsFoundByItsExactScalars() throws {
        let source = "Z\u{E9}lie : Je pr\u{E9}f\u{E8}re le th\u{E9}."
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let span = FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)
        let nfc = "le th\u{E9}.", nfd = "le the\u{301}."
        #expect(nfc == nfd)
        #expect(SourceAttributionProof.createInChunk(source: source, quote: nfc, speaker: "Z\u{E9}lie",
            sourceDigest: digest, chunkSpan: span) != nil)
        #expect(SourceAttributionProof.createInChunk(source: source, quote: nfd, speaker: "Z\u{E9}lie",
            sourceDigest: digest, chunkSpan: span) == nil)
    }

    /// Received text compares as UTF-8 bytes, as in Rust: an object, an attribution or a speaker spelled with
    /// a decomposed accent is not the precomposed text in the source, though
    /// `String ==` calls the two equal.
    @Test func receivedTextComparesAsUTF8Bytes() throws {
        let quote = "Je pr\u{E9}f\u{E8}re le th\u{E9}."
        let source = "Z\u{E9}lie : " + quote
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let span = FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)
        let proof = try #require(SourceAttributionProof.createInChunk(source: source, quote: quote, speaker: "Z\u{E9}lie",
            sourceDigest: digest, chunkSpan: span))
        #expect(proof.validatesFact(source, subject: "Z\u{E9}lie", object: "th\u{E9}", evidence: quote, attribution: "Z\u{E9}lie"))
        #expect("th\u{E9}" == "the\u{301}" && "Z\u{E9}lie" == "Ze\u{301}lie")
        #expect(!proof.validatesFact(source, subject: "Z\u{E9}lie", object: "the\u{301}", evidence: quote, attribution: "Z\u{E9}lie"))
        #expect(!proof.validatesFact(source, subject: "Z\u{E9}lie", object: "th\u{E9}", evidence: quote, attribution: "Ze\u{301}lie"))
        #expect(SourceAttributionProof.createInChunk(source: source, quote: quote, speaker: "Ze\u{301}lie",
            sourceDigest: digest, chunkSpan: span) == nil)
        let decomposed = SourceAttributionProof(speaker: "Ze\u{301}lie", headerSpan: proof.headerSpan,
            evidenceSpan: proof.evidenceSpan, sourceDigest: digest)
        #expect(decomposed == proof)
        #expect(!decomposed.validatesSource(source, subject: "Z\u{E9}lie", evidence: quote))
    }

    @Test func governingDateExcerptKeepsExactRangesAndRejectsAmbiguity() throws {
        let prefix = "前文🙂\n"
        let excerpt = "Date: 2026-08-01\nUtilisateur : J’ai couru hier."
        let source = prefix + excerpt
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let span = FactSourceSpan(start: prefix.unicodeScalars.count, end: source.unicodeScalars.count,
            startUTF8Byte: prefix.utf8.count, endUTF8Byte: source.utf8.count)
        let proof = try #require(SourceAttributionProof.createInChunk(source: excerpt, quote: excerpt,
            speaker: "Utilisateur", sourceDigest: digest, chunkSpan: span))
        #expect(proof.evidenceSpan == span)
        #expect(proof.headerSpan.startUTF8Byte == prefix.utf8.count + "Date: 2026-08-01\n".utf8.count)
        #expect(proof.validatesSource(source, subject: "Utilisateur", evidence: excerpt))
        for bad in ["prose\nuser: I ran yesterday.", "Date: yesterday\nuser: I ran yesterday.",
            "Date: 2026-08-01\nDate: 2026-08-02\nuser: I ran yesterday.",
            "Date: 2026-08-01\nuser: one\nassistant: two", "Date: 2026-08-01\nuser:",
            "Date: 2026-08-01\nuser: one\nuser: two"] {
            let digest = SHA256.hash(data: Data(bad.utf8)).map { String(format: "%02x", $0) }.joined()
            #expect(SourceAttributionProof.createInChunk(source: bad, quote: bad, speaker: "user", sourceDigest: digest,
                chunkSpan: .init(start: 0, end: bad.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: bad.utf8.count)) == nil)
        }
        #expect(SourceAttributionProof.createInChunk(source: excerpt, quote: excerpt, speaker: "assistant", sourceDigest: digest, chunkSpan: span) == nil)
    }

    @Test func frenchHeaderSpacingPreservesExactProofRangesAndGuards() throws {
        let quote = "Je préfère le thé."
        let prefix = "前文🙂\n"
        for spacing in [" ", "\u{00a0}", " \u{00a0}"] {
            let header = "Utilisateur" + spacing + ":"
            let chunk = header + " " + quote
            let source = prefix + chunk
            let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
            let range = FactSourceSpan(start: prefix.unicodeScalars.count, end: source.unicodeScalars.count,
                startUTF8Byte: prefix.utf8.count, endUTF8Byte: source.utf8.count)
            let proof = try #require(SourceAttributionProof.createInChunk(source: chunk, quote: quote,
                speaker: "Utilisateur", sourceDigest: digest, chunkSpan: range))
            #expect(proof.headerSpan.start == prefix.unicodeScalars.count)
            #expect(proof.headerSpan.end == (prefix + header).unicodeScalars.count)
            #expect(proof.headerSpan.startUTF8Byte == prefix.utf8.count)
            #expect(proof.headerSpan.endUTF8Byte == (prefix + header).utf8.count)
            #expect(proof.validatesFact(source, subject: "Utilisateur", object: "thé", evidence: quote, attribution: "Utilisateur"))
            #expect(!proof.validatesFact(source, subject: "Jean", object: "thé", evidence: quote, attribution: "Utilisateur"))
            #expect(!proof.validatesFact(source, subject: "Utilisateur", object: "thé", evidence: quote, attribution: "assistant"))
            let restored = try JSONDecoder().decode(SourceAttributionProof.self, from: JSONEncoder().encode(proof))
            #expect(restored.validatesSource(source, subject: "Utilisateur", evidence: quote))
            let shortened = SourceAttributionProof(speaker: proof.speaker,
                headerSpan: FactSourceSpan(start: proof.headerSpan.start, end: proof.headerSpan.end - 1,
                    startUTF8Byte: proof.headerSpan.startUTF8Byte, endUTF8Byte: proof.headerSpan.endUTF8Byte - 1),
                evidenceSpan: proof.evidenceSpan, sourceDigest: digest)
            #expect(!shortened.validatesSource(source, subject: "Utilisateur", evidence: quote))
        }
        for header in [" Utilisateur :", "Utilisateur\t:", "Date :", "> Utilisateur :", "\"Utilisateur :"] {
            let source = header + " " + quote
            let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
            #expect(SourceAttributionProof.createInChunk(source: source, quote: quote, speaker: "Utilisateur", sourceDigest: digest,
                chunkSpan: FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)) == nil)
        }
        let source = "Utilisateur : ancien\nAssistant\u{00a0}: " + quote
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        #expect(SourceAttributionProof.createInChunk(source: source, quote: quote, speaker: "Utilisateur", sourceDigest: digest,
            chunkSpan: FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)) == nil)
    }

    @Test func shortQuoteKeepsSeparateExactHeaderAndRejectsForgedProofs() throws {
        let quote = "Consider stretching daily."
        let source = "assistant: " + String(repeating: "context ", count: 200) + "\n" + quote
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let span = FactSourceSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)
        let proof = try #require(SourceAttributionProof.createInChunk(source: source, quote: quote,
            speaker: "assistant", sourceDigest: digest, chunkSpan: span))
        let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "fixture", modelVersion: "1",
            schemaVersion: "1", extractorKind: .specializedModel, maximumInputCharacters: 4000, maximumFactsPerSource: 8)
        let request = FactExtractionRequest(sourceID: "source", sourceDigest: digest, sourceText: source,
            eligibleSourceSpans: [span], maximumFacts: 8)
        func candidate(_ proof: SourceAttributionProof?, object: String = "stretching daily") -> FactCandidate {
            FactCandidate(subject: "assistant", predicate: "recommended", object: object, evidenceQuote: quote,
                confidence: 0.9, sourceAttributionProof: proof)
        }
        func grounded(_ candidate: FactCandidate) -> FactGroundingReport {
            FactGroundingValidator.validate(response: .init(sourceDigest: digest, providerID: "fixture", modelID: "fixture",
                modelVersion: "1", schemaVersion: "1", candidates: [candidate]), request: request,
                originalSource: source, expectedSpec: spec)
        }
        #expect(grounded(candidate(nil)).accepted.isEmpty)
        #expect(grounded(candidate(proof)).accepted.first?.sourceAttributionProof == proof)
        #expect(grounded(candidate(proof, object: "invented medication")).accepted.isEmpty)
        let restored = try JSONDecoder().decode(SourceAttributionProof.self, from: JSONEncoder().encode(proof))
        #expect(restored.validatesSource(source, subject: "assistant", evidence: quote))
        for bad in [SourceAttributionProof(speaker: "user", headerSpan: proof.headerSpan, evidenceSpan: proof.evidenceSpan, sourceDigest: digest),
            SourceAttributionProof(speaker: proof.speaker, headerSpan: proof.headerSpan, evidenceSpan: proof.evidenceSpan, sourceDigest: String(repeating: "0", count: 64)),
            SourceAttributionProof(speaker: proof.speaker, headerSpan: .init(start: 1, end: proof.headerSpan.end,
                startUTF8Byte: 1, endUTF8Byte: proof.headerSpan.endUTF8Byte), evidenceSpan: proof.evidenceSpan, sourceDigest: digest)] {
            #expect(grounded(candidate(bad)).accepted.isEmpty)
        }
        #expect(!proof.validatesSource(source.replacingOccurrences(of: "\nConsider", with: "\nuser: Consider"), subject: "assistant", evidence: quote))
        #expect(SourceAttributionProof.createInChunk(source: "assistant: first\nuser: " + quote, quote: quote,
            speaker: "assistant", sourceDigest: digest, chunkSpan: span) == nil)
        #expect(SourceAttributionProof.createInChunk(source: source + "\n" + quote, quote: quote,
            speaker: "assistant", sourceDigest: digest, chunkSpan: span) == nil)
        #expect(SourceAttributionProof.createInChunk(source: "assistant: " + String(repeating: "x", count: 601),
            quote: String(repeating: "x", count: 601), speaker: "assistant", sourceDigest: digest, chunkSpan: span) == nil)
        let prefix = "前文\n"
        let chunkSpan = FactSourceSpan(start: prefix.unicodeScalars.count, end: (prefix + source).unicodeScalars.count,
            startUTF8Byte: prefix.utf8.count, endUTF8Byte: (prefix + source).utf8.count)
        let fullDigest = SHA256.hash(data: Data((prefix + source).utf8)).map { String(format: "%02x", $0) }.joined()
        let chunkProof = try #require(SourceAttributionProof.createInChunk(source: source, quote: quote,
            speaker: "assistant", sourceDigest: fullDigest, chunkSpan: chunkSpan))
        #expect(chunkProof.validatesSource(prefix + source, subject: "assistant", evidence: quote))
        let raw = candidate(proof)
        if case .accepted(let canonical) = CanonicalFactNormalizer.normalize(.init(candidate: raw)) {
            #expect(canonical.payloadVersion == 2)
            #expect(canonical.sourceAttributionProof == proof)
        } else { Issue.record("proof-bearing recommendation must retain canonical proof") }
    }
}
