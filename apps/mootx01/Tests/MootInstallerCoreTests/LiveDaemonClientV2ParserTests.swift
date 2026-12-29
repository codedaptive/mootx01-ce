// LiveDaemonClientV2ParserTests.swift
//
// v2 envelope, paging, batch get, refusal frames, through QueuedResponseProtocol
// (no network). The tests live in LiveDaemonClientV2ParserTests+<behaviour>.swift
// beside this file.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - LiveDaemonClient v2 parser tests

@Suite(.serialized)
struct LiveDaemonClientV2ParserTests {

    /// Page fixtures: 200 rows with a cursor, then 7 rows, 207 distinct ids.
    func pageFixtures() throws -> (page1: Data, page2: Data, rows: [(id: String, subject: String)], cursor: String) {
        let page1 = try fixtureData("swift_memory_list_page1.json")
        let page2 = try fixtureData("swift_memory_list_page2.json")
        let rows = try pageRows(page1) + pageRows(page2)
        let cursor = try fixtureDataObject(page1)["next_cursor"] as? String ?? ""
        return (page1, page2, rows, cursor)
    }
}
