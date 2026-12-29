// BatchPreloadTests.swift
//
// BatchPreload hands the pre-batch map out once per (table, rowKey) and nil
// for every later ask; a nil map gives nil always.

import Testing
import Foundation
import SubstrateTypes
@testable import ConvergenceKitCloudKit

@Suite("BatchPreload")
struct BatchPreloadTests {

    static let rowA = UUID(uuidString: "00000000-0000-0000-0000-00000000000A")!
    static let rowB = UUID(uuidString: "00000000-0000-0000-0000-00000000000B")!
    static let map: [String: HLC] = [
        "notes|00000000-0000-0000-0000-00000000000A": HLC(physicalTime: 500, logicalCount: 0, nodeID: 1),
    ]

    struct Ask: Sendable, CustomTestStringConvertible {
        let table: String
        let rowKey: UUID
        let getsMap: Bool
        var testDescription: String { "\(table)|\(rowKey.uuidString.suffix(1)) -> \(getsMap ? "map" : "nil")" }
    }

    @Test("asks in order get the map only for a row's first ask", arguments: [
        (true, [
            Ask(table: "notes", rowKey: BatchPreloadTests.rowA, getsMap: true),
            Ask(table: "notes", rowKey: BatchPreloadTests.rowA, getsMap: false),
            Ask(table: "notes", rowKey: BatchPreloadTests.rowB, getsMap: true),
            Ask(table: "tags", rowKey: BatchPreloadTests.rowA, getsMap: true),
            Ask(table: "notes", rowKey: BatchPreloadTests.rowB, getsMap: false),
        ]),
        (false, [
            Ask(table: "notes", rowKey: BatchPreloadTests.rowA, getsMap: false),
            Ask(table: "notes", rowKey: BatchPreloadTests.rowA, getsMap: false),
            Ask(table: "tags", rowKey: BatchPreloadTests.rowB, getsMap: false),
        ]),
    ])
    func stamps(hasMap: Bool, asks: [Ask]) {
        var preload = BatchPreload(hasMap ? Self.map : nil)
        for ask in asks {
            let got = preload.stamps(table: ask.table, rowKey: ask.rowKey)
            #expect(got == (ask.getsMap ? Self.map : nil), "\(ask.testDescription)")
        }
    }
}
