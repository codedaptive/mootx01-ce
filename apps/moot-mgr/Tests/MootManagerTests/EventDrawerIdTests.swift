// EventDrawerIdTests.swift
//
// Wire-contract tests for the graph and event payloads (moot-mgr store-read leg).
//
//   EventPayload carries `drawerId` (the estate row UUID string from
//        EventRow.rowIDStr; empty string projects to nil → JSON null).
//
// These tests build payloads in memory. The ones that read a started manager's
// store (event projection, eventsPayload, the topology enrichment cache) are in
// the integration target's VizV2ProxyTests.swift.

import Testing
import Foundation
import ObserverSink
import LatticeLib
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - EventPayload.drawerId

struct EventDrawerIdTests {

    @Test("EventPayload JSON always carries the drawerId key — null when nil")
    func drawerIdExplicitNull() throws {
        let withId = EventPayload(ts: "1970-01-01T00:00:00.000Z", kind: "capture",
                                  nounType: 1, estate: "e", dropbox: "d",
                                  drawerId: "ABC-123")
        let withIdObj = try jsonDict(withId)
        #expect((withIdObj["drawerId"] as? String) == "ABC-123")

        let withoutId = EventPayload(ts: "1970-01-01T00:00:00.000Z", kind: "capture",
                                     nounType: 1, estate: "e", dropbox: "d",
                                     drawerId: nil)
        let withoutIdObj = try jsonDict(withoutId)
        #expect(withoutIdObj.keys.contains("drawerId"), "drawerId key must be present")
        #expect(withoutIdObj["drawerId"] is NSNull, "nil drawerId must encode as JSON null")
    }
}
