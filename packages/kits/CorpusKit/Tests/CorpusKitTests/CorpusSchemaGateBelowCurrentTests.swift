import PersistenceKit
import Testing
@testable import CorpusKit

struct CorpusSchemaGateBelowCurrentTests {
    @Test func belowCurrentSchemaCases() async throws {
        let former = BelowCurrentSchema(
            reason: "corpus schema New is recorded under its former id Old at version 2", stored: 0, required: 5)
        let cases: [([String: Int], BelowCurrentSchema?)] = [
            (["K": 5, "New": 5], nil),
            (["K": 0], nil),
            (["K": 6], nil),
            (["K": 3], BelowCurrentSchema(
                reason: "corpus schema K is at version 3, current is 5", stored: 3, required: 5)),
            (["Old": 2, "New": 0], former),
            (["Old": 2, "New": 5], nil),
            (["Old": 2, "K": 3], former),
        ]
        for (versions, expected) in cases {
            let below = try await CorpusSchemaGate.belowCurrent(
                declarations: [SchemaDeclaration(kitID: "K", version: 5, tables: []),
                               SchemaDeclaration(kitID: "New", version: 5, tables: [])],
                formerKitIDs: [("Old", "New")], version: { versions[$0, default: 0] })
            #expect(below == expected, "versions: \(versions)")
        }
    }
}
