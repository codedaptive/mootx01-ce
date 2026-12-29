// QueryArgumentsTests.swift
//
// `mootx01 query` makes one tool call from its argv:
// tool arguments as `--key value`
// pairs with or without a `--` separator, `--db` / `--json` as the command's
// own options before a `--`, values decoded as JSON when they parse.
// Cases come from the conformance fixture `Tests/Fixtures/query_tool_arguments.json`.

import Foundation
import Testing
@testable import mootx01

private struct QueryVector: Decodable {
    struct Case: Decodable {
        let argv: [String]
        let verb: String?
        let db: String?
        let json: Bool?
        let error: Bool?
    }
    let cases: [Case]
}

/// apps/mootx01/Tests/Fixtures/query_tool_arguments.json — two components up
/// from this file (file, suite dir) lands in Tests/.
private let vectorURL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .appendingPathComponent("Fixtures/query_tool_arguments.json")

@Test("query argv yields the shared vector's verb, options and tool arguments")
func queryArgvMatchesTheSharedVector() throws {
    let data = try Data(contentsOf: vectorURL)
    let vector = try JSONDecoder().decode(QueryVector.self, from: data)
    // The expected arguments, read as untyped JSON for an NSDictionary compare.
    let raw = try JSONSerialization.jsonObject(with: data) as! [String: Any]
    let rawCases = raw["cases"] as! [[String: Any]]
    #expect(!vector.cases.isEmpty)
    for (c, rawCase) in zip(vector.cases, rawCases) {
        if c.error == true {
            #expect(throws: (any Error).self, "\(c.argv) must be refused") {
                let command = try QueryCommand.parse(c.argv)
                _ = try QueryCommand.toolArguments(QueryCommand.toolArgumentTokens(command.remaining))
            }
            continue
        }
        let command = try QueryCommand.parse(c.argv)
        #expect(command.verb == c.verb, "\(c.argv)")
        #expect(command.db == c.db, "\(c.argv)")
        #expect(command.json == c.json, "\(c.argv)")
        let arguments = try QueryCommand.toolArguments(QueryCommand.toolArgumentTokens(command.remaining))
        let expected = rawCase["arguments"] as! [String: Any]
        #expect(NSDictionary(dictionary: arguments).isEqual(to: expected), "\(c.argv): \(arguments) vs \(expected)")
    }
}
