// WireFormatTests.swift
//
// WireFormat's sortable HLC and job filename (WireFormat.swift), in the supporting-type suite.

import Testing
import Foundation
import SubstrateTypes
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
@testable import QueueKit

extension SupportingTypeTests {

    @Test func sortableHLCFormat() {
        // QUEUEKIT_INTERFACE § 2 `sortableHLC`: {physicalTime:016d}-{logicalCount:08d}-
        //          {nodeID_unsigned:010d}
        let hlc = HLC(
            physicalTime: 1747526400000,
            logicalCount: 0,
            nodeID: Int32(bitPattern: 3735928559))  // 0xDEADBEEF
        let s = WireFormat.sortableHLC(hlc)
        #expect(s == "0001747526400000-00000000-3735928559")
    }

    @Test func filenameMatchesSpecExample() {
        // Concrete example:
        // 0001747526400000-00000000-3735928559-deadbeef00...
        let job = Job(
            id: JobID(rawValue: "deadbeef000000000000000000000000"),
            streamID: StreamID(rawValue: "my-stream"),
            submittedAt: HLC(
                physicalTime: 1747526400000,
                logicalCount: 0,
                nodeID: Int32(bitPattern: 3735928559)),
            priority: 50,
            payload: Data(),
            extensions: [:])
        let filename = WireFormat.filename(for: job)
        #expect(filename ==
            "0001747526400000-00000000-3735928559-my-stream-deadbeef000000000000000000000000")
    }
}
