// PassageViews: frozen-oracle partitions, budgets and ordering. Oracle rows: TestSupport+PassageViews.swift.

import Testing
import Foundation
@testable import ContextDistillLib

@Suite("PassageViews")
struct PassageViewsTests {
    @Test func frozenPythonOracleAndExactPartition() throws {
        let rows = try JSONDecoder().decode([Row].self, from: Data(Self.oracle.utf8))
        #expect(rows.count == 71)
        for row in rows {
            let actual = try PassageViews.build(body: row.body, query: row.query, budget: row.budget)
            #expect(actual == row.expected, "body=\(row.body.debugDescription) query=\(row.query)")
            #expect(Array(actual.plain.fullText.utf8) == Array(row.body.utf8))
            if row.query.isEmpty { #expect(Array(actual.ordered.fullText.utf8) == Array(row.body.utf8)) }
            for result in [actual.plain, actual.ordered] {
                let source = Array(row.body.unicodeScalars)
                let ordered = result.spans.flatMap { Array(source[$0[0]..<$0[1]]) }
                #expect(Array(String(String.UnicodeScalarView(ordered)).utf8) == Array(result.fullText.utf8))
                var cursor = 0
                for span in result.spans.sorted(by: { $0[0] < $1[0] }) {
                    #expect(span[0] == cursor && span[1] > span[0]); cursor = span[1]
                }
                #expect(cursor == source.count)
                #expect(Array((result.text + result.continuation).utf8) == Array(result.fullText.utf8))
                #expect(result.returnedBytes == result.text.utf8.count)
            }
        }
    }
    @Test func explicitOversizedFirstGroupAndNoSkipping() throws {
        let result = try PassageViews.skim(body: "é🙂\n\nsmall", budget: 1, ordered: false)
        #expect(result.text == "é🙂\n\n")
        #expect(!result.budgetHonored && !result.complete)
        #expect(result.returnedBytes == 8 && result.continuation == "small")
        let blocked = try PassageViews.skim(body: "a\n\nlarge group\n\nx", budget: 5, ordered: false)
        #expect(blocked.text == "a\n\n" && blocked.continuation == "large group\n\nx")
        #expect(PassageViews.orderReducer(body: "a\n\nb", query: "b") == "b\n\na")
    }
    @Test func rejectsNonpositiveBudgets() {
        #expect(throws: PassageViewError.invalidBudget) { try PassageViews.build(body: "", query: "", budget: 0) }
        #expect(throws: PassageViewError.invalidBudget) { try PassageViews.build(body: "", query: "", budget: -1) }
    }
}
