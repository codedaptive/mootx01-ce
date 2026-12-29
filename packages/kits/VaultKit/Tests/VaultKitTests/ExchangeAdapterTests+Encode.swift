import Testing
import Foundation
@testable import VaultKit

extension ExchangeAdapterTests {

    // MARK: - Write side (programmatic export)

    @Test("canonical encode matches the shared byte-identity fixture")
    func canonicalEncodeMatchesFixture() throws {
        let adapter = ExchangeAdapter()
        let export = try adapter.decode(Data(contentsOf: Self.fixtureURL))
        let encoded = try adapter.encode(export)
        let expected = try Data(contentsOf: Self.canonicalFixtureURL)
        #expect(encoded == expected)
    }

    @Test("re-encode is byte-stable: encode∘decode is idempotent on canonical form")
    func reEncodeIsByteStable() throws {
        let adapter = ExchangeAdapter()
        let first = try adapter.encode(adapter.decode(Data(contentsOf: Self.fixtureURL)))
        let second = try adapter.encode(adapter.decode(first))
        #expect(first == second)
    }

    @Test("encode preserves the corpus name and decode reads it back")
    func encodePreservesName() throws {
        let adapter = ExchangeAdapter()
        let export = ExchangeExport(name: "my-palace", notes: [
            NoteIR(stableSourceKey: "n1", body: [Block(text: "hello")]),
        ])
        let decoded = try adapter.decode(adapter.encode(export))
        #expect(decoded.name == "my-palace")
        #expect(decoded.notes == export.notes)
    }
}
