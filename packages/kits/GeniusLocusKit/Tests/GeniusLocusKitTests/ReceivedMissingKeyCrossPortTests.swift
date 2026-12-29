import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

/// A received fact missing a key the typed `KGFact` decode requires (`id`,
/// `subject`, `predicate`, `object`, `sourceDrawerID`, `filedAt`), read from
/// the shared fixture `Tests/Fixtures/adr032033/P14-missing-key-artifacts.json`.
/// Both ports refuse every case and read both bases. This port refuses through
/// the typed decode in the receiver's read (`receivedFacts`); Rust reads facts
/// from a `Value` and refuses a missing required key rather than taking it as
/// "" or 0. Rust twin: `derivation_receiver::missing_key_tests`.
@Suite("Received missing keys, cross-port")
struct ReceivedMissingKeyCrossPortTests {
    private struct Fixture: Decodable {
        struct Case: Decodable { let name: String; let artifactID: String; let missingKey: String; let text: String }
        let bases: [String: String]
        let refused: [Case]

        static func load() throws -> Self {
            let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
                .appendingPathComponent("Fixtures/adr032033/P14-missing-key-artifacts.json")
            return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
        }
    }

    @Test("every missing required key is refused; both bases read")
    func everyMissingRequiredKeyIsRefused() throws {
        let f = try Fixture.load()
        #expect(f.bases.count == 2)
        for (artifactID, base) in f.bases {
            let facts = try GeniusLocusKit.receivedFacts([artifactID: Data(base.utf8)]).facts
            #expect(facts.map(\.subject) == ["Ada"], "\(artifactID)")
        }
        #expect(f.refused.count == 12)
        #expect(Set(f.refused.map(\.missingKey)) == ["id", "subject", "predicate", "object", "sourceDrawerID", "filedAt"])
        for c in f.refused {
            #expect(throws: DecodingError.self, "\(c.name)") {
                try GeniusLocusKit.receivedFacts([c.artifactID: Data(c.text.utf8)])
            }
        }
    }
}
