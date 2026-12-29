import Foundation
import LatticeLib
import Testing
@testable import GeniusLocusKit

/// The `fdc-score.v2` artifact both ports write and read. The shared fixture
/// `Tests/Fixtures/adr032033/P10-fdc-score-artifact.json` holds one artifact as
/// both ports write it: the canonical encoding with this port's property names
/// as wire keys (`packageID`, `providerRecipeID`, `catalogID`,
/// `policyProfileID`, `coverage.coveredLabelIDs`), and every `rawScore` in
/// `JSONEncoder`'s number form, which Rust writes too. Its scores are integral
/// (`1`) and below 1e-4 (`1e-05`). It decodes through the receive entry point
/// and this port's encoder writes exactly its bytes, which both receivers'
/// artifact checks require; the Rust test asserts the same of Rust's encoder,
/// so each port accepts the other's artifact. `P10-fdc-score-numbers.json`
/// pins the number form value by value. Rust twin:
/// `received_json::fdc_score_artifact_tests`.
@Suite("fdc-score.v2 artifact, cross-port")
struct FdcScoreArtifactCrossPortTests {
    private struct Fixture: Decodable {
        let artifact: String
        let expected: LatticeScoreResult

        static func load() throws -> Self {
            let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
                .appendingPathComponent("Fixtures/adr032033/P10-fdc-score-artifact.json")
            return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
        }
    }

    @Test("the shared artifact decodes through the entry point and re-encodes to its own bytes")
    func theSharedArtifactRoundTrips() throws {
        let f = try Fixture.load()
        let bytes = Data(f.artifact.utf8)
        let score = try ReceivedJSON.decode(LatticeScoreResult.self, from: bytes)
        #expect(score == f.expected)
        #expect(score.packageID == "gliclass-fdc@1")
        #expect(score.coverage.coveredLabelIDs == ["label-004", "label-005"])
        #expect(try DerivationIdentity.canonicalData(score) == bytes)
    }

    /// Every edge value of the shared number fixture: this port's encoder
    /// writes exactly the fixture text (the fixture was measured from it), and
    /// the text decodes back to the same bits. Rust twin:
    /// `the_fdc_score_number_form_matches_the_shared_fixture`.
    @Test("the number form matches the shared edge-value fixture")
    func numberFormMatchesTheSharedFixture() throws {
        struct Numbers: Decodable { struct Case: Decodable { let bits: String; let text: String }; let cases: [Case] }
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P10-fdc-score-numbers.json")
        let numbers = try JSONDecoder().decode(Numbers.self, from: Data(contentsOf: url))
        #expect(numbers.cases.count == 27)
        for c in numbers.cases {
            let value = Double(bitPattern: try #require(UInt64(c.bits, radix: 16)))
            let expected = #"{"code":"fdc:001","rawScore":"# + c.text + #","scoreKind":"sigmoid"}"#
            let bytes = try DerivationIdentity.canonicalData(LatticeScore(code: "fdc:001", rawScore: value, scoreKind: .sigmoid))
            #expect(String(decoding: bytes, as: UTF8.self) == expected, "\(c.text)")
            let decoded = try JSONDecoder().decode(LatticeScore.self, from: Data(expected.utf8))
            #expect(decoded.rawScore.bitPattern == value.bitPattern, "\(c.text)")
        }
    }

    /// The artifact's wire keys spell identifiers with `ID` (`packageID`,
    /// `providerRecipeID`, `catalogID`, `policyProfileID`, `coveredLabelIDs`).
    /// The non-canonical `Id` spelling of those keys is refused by the typed
    /// decode, so such bytes are never read as a score. Neither port writes it.
    @Test("a non-canonical wire-key spelling does not decode")
    func theOldRustSpellingDoesNotDecode() throws {
        var text = try Fixture.load().artifact
        for (key, old) in [("packageID", "packageId"), ("providerRecipeID", "providerRecipeId"), ("catalogID", "catalogId"),
                           ("policyProfileID", "policyProfileId"), ("coveredLabelIDs", "coveredLabelIds")] {
            #expect(text.components(separatedBy: "\"\(key)\"").count == 2, "\(key)")
            text = text.replacingOccurrences(of: "\"\(key)\"", with: "\"\(old)\"")
        }
        #expect(throws: DecodingError.self) { try ReceivedJSON.decode(LatticeScoreResult.self, from: Data(text.utf8)) }
    }
}
