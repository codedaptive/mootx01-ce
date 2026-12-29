import FactExtractionKit
import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit

/// Received text compares as UTF-8 bytes in this port, as Rust compares
/// `String`s. NFC and NFD spellings of
/// one subject are equal under `String ==` and different here.
@Suite("Received text compares as UTF-8 bytes")
struct ReceivedTextComparisonTests {
    private static let nfc = "Jos\u{E9}", nfd = "Jose\u{301}"

    @Test("NFC and NFD spellings of one subject do not compare equal")
    func nfcAndNFDDiffer() {
        #expect(Self.nfc == Self.nfd)
        #expect(!ReceivedText.equal(Self.nfc, Self.nfd))
        #expect(ReceivedText.equal(Self.nfc, "Jos\u{E9}"))
        #expect(!ReceivedText.equal(TypedValue.text(Self.nfc), Self.nfd))
        #expect(ReceivedText.equal(TypedValue.text(Self.nfc), Self.nfc))
        #expect(!ReceivedText.equal(TypedValue.int(1), "1"))
    }

    /// A received reason is split on bytes with empty pieces kept, as Rust's
    /// `str::split`: U+037E GREEK QUESTION MARK, which
    /// `Character ==` calls `;`, is not a separator.
    @Test("a reason splits on bytes: U+037E is not a separator and empty pieces stay")
    func reasonsSplitOnBytes() {
        #expect(Character("\u{037E}") == ";")
        #expect(ReceivedText.split("a\u{037E}b;c", on: ";") == ["a\u{037E}b", "c"])
        #expect(ReceivedText.split("a;;b,", on: ";") == ["a", "", "b,"])
        #expect(ReceivedText.split("x,,y", on: ",") == ["x", "", "y"])
        #expect(ReceivedText.splitOnce("d=a=b", on: "=")! == ("d", "a=b"))
        #expect(ReceivedText.splitOnce("none", on: "=") == nil)
        #expect(ReceivedText.stripPrefix("qualified-exclusions-v1:x", "qualified-exclusions-v1:") == "x")
    }

    /// The coverage exclusion parse (`exclusionsCurrent`) reads a reason the
    /// way Rust `exclusions_current` does: two clauses joined by U+037E are one
    /// malformed clause, and an empty shape id refuses.
    @Test("the coverage exclusion parse refuses a U+037E separator and an empty shape id")
    func exclusionParseIsByteExact() throws {
        let digest = String(repeating: "a", count: 64), other = String(repeating: "b", count: 64)
        func result(_ reason: String) throws -> DerivationResult {
            let revision = SourceRevision(estateID: "estate", sourceID: "source", contentDigest: "content",
                                          contextRevision: "content-kind:0")
            return try DerivationResult(workKey: WorkKey(sourceRevision: revision, taskID: "fact-extraction",
                    semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "policy"),
                producerDeviceID: "peer", packageID: "model@1", providerRecipeID: "recipe", qualityProfileID: "profile",
                outcome: .completeEmpty, coverage: DerivationCoverage(requestedShapeIDs: ["birthday"],
                    coveredRangesByShape: [:], complete: true, reason: reason), artifactRefs: [], createdAt: 0)
        }
        func current(_ body: String) throws -> Bool {
            FactCoverageCounts.exclusionsCurrent(try result("qualified-exclusions-v1:" + body), shapes: ["relationship"],
                currentBase: nil)
        }
        #expect(try current("\(digest)=birthday;\(other)=anniversary"))
        #expect(try !current("\(digest)=birthday\u{037E}\(other)=anniversary"))
        #expect(try !current("\(digest)=birthday,,anniversary"))
        #expect(try !current("\(digest)=birthday;"))
    }

    /// A whole value compares every string it holds, dictionary keys and
    /// values included, as bytes, and keeps `==` for everything else.
    @Test("a whole value with an NFD string differs from its NFC twin")
    func wholeValuesCompareStringsAsBytes() {
        struct Value: Equatable { let subject: String; let fields: [String: String]; let score: Double; let note: String? }
        let base = Value(subject: Self.nfc, fields: ["city": "Paris", "who": Self.nfc], score: 0, note: Self.nfc)
        #expect(ReceivedText.equal(value: base, Value(subject: Self.nfc, fields: ["who": Self.nfc, "city": "Paris"],
                                                     score: -0.0, note: Self.nfc)))
        for twin in [Value(subject: Self.nfd, fields: base.fields, score: 0, note: Self.nfc),
                     Value(subject: Self.nfc, fields: ["city": "Paris", "who": Self.nfd], score: 0, note: Self.nfc),
                     Value(subject: Self.nfc, fields: base.fields, score: 0, note: Self.nfd)] {
            #expect(base == twin)
            #expect(!ReceivedText.equal(value: base, twin))
        }
    }
}
