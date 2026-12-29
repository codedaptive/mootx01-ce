// The first-sentence vectors: ResultComposer's first-sentence truncator, and the
// bestSpan column of the structured row and the S1 text row, checked against every
// case of the shared fixture Tests/Conformance/first_sentence_fixtures.json, which
// both ports read. The tests read that file from disk, so they run in the
// integration group.

import Testing
import Foundation
import ServingLib
@testable import AriaMCP

@Suite("Composer first-sentence vectors over the shared fixture")
struct ComposerFirstSentenceFixtureTests {

    private struct FirstSentenceFixture: Decodable {
        struct Case: Decodable {
            let name: String
            let input: String
            let expected: String
        }
        let cases: [Case]
    }

    private func firstSentenceCases() throws -> [FirstSentenceFixture.Case] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/first_sentence_fixtures.json")
            .standardizedFileURL
        let fixture = try JSONDecoder().decode(FirstSentenceFixture.self, from: Data(contentsOf: url))
        #expect(!fixture.cases.isEmpty, "first-sentence fixture must have cases")
        return fixture.cases
    }

    @Test("first_sentence_vectors_truncator")
    func firstSentenceVectorsTruncator() throws {
        for vector in try firstSentenceCases() {
            let actual = ResultComposer.truncateFirstSentence(vector.input)
            #expect(Array(actual.utf8) == Array(vector.expected.utf8), "[\(vector.name)] truncator mismatch")
            let reapplied = ResultComposer.truncateFirstSentence(vector.expected)
            #expect(Array(reapplied.utf8) == Array(vector.expected.utf8), "[\(vector.name)] truncator not idempotent on its output")
        }
    }

    @Test("first_sentence_vectors_structured_row")
    func firstSentenceVectorsStructuredRow() throws {
        for vector in try firstSentenceCases() {
            let row = CandidateRowData(id: "VECTOR-ID", subject: "VECTOR-SUBJECT",
                                       bestSpan: vector.input, eventTime: "")
            guard case .object(let object) = ResultComposer.structuredRowObject(row) else {
                Issue.record("[\(vector.name)] structured row must be an object")
                continue
            }
            let expected: JSONValue? = vector.expected.isEmpty ? nil : .string(vector.expected)
            #expect(object["bestSpan"] == expected, "[\(vector.name)] structured bestSpan mismatch")
        }
    }

    @Test("first_sentence_vectors_text_row")
    func firstSentenceVectorsTextRow() throws {
        for vector in try firstSentenceCases() {
            let row = CandidateRowData(id: "VECTOR-ID", subject: "VECTOR-SUBJECT",
                                       bestSpan: vector.input, eventTime: "")
            let columns = ResultComposer.renderS1Row(row).components(separatedBy: " · ")
            let column = try #require(columns.count == 6 ? columns[2] : nil, "[\(vector.name)] S1 row must have six columns")
            let expected = vector.expected.isEmpty ? "-" : vector.expected
            #expect(Array(column.utf8) == Array(expected.utf8), "[\(vector.name)] S1 bestSpan mismatch")
        }
    }
}
