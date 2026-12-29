// AuditDedupFixtures.swift
//
// The rows of AuditEventRecordTests: each row's events as (event-ID slot, HLC)
// pairs, the write path, and the count of records the audit log must keep.
// The dedup key is (eventID, full HLC) (SPEC I-6, C-5).
//
// nodeIDs 1 and 17 share their low four bits (rows a, b). nodeIDs 1 and 257
// share their low eight bits (row e), and physical times 2^40 apart share
// their low 40 bits (row f): the public `HLC.packed` keeps only node low 8,
// logical low 16 and physical low 40 bits, so it collides on rows e and f.
// Row d differs only in event ID, so a key without eventID merges it; row g
// differs only in logical count, so a key without logicalCount merges it. The
// full key keeps every pair in rows a, b, d, e, f and g apart.

import Testing
import SubstrateTypes

/// The audit-log write call a row uses.
enum AuditDedupPath: Sendable { case append, appendBatch }

/// One event of a row: `slot` picks the row's event ID (equal slots share
/// one UUID within a run), `hlc` is the event's HLC.
struct AuditDedupEvent: Sendable {
    let slot: Int
    let hlc: HLC
}

/// One dedup case and the record count it must leave in the audit log.
struct AuditDedupRow: Sendable, CustomTestStringConvertible {
    /// The row's label in the test report.
    let name: String
    /// The write call under test.
    let path: AuditDedupPath
    /// The events written, in order.
    let events: [AuditDedupEvent]
    /// The record count after the writes, from the contract.
    let expectedCount: Int

    /// The label Swift Testing shows for this argument.
    var testDescription: String { name }
}

/// The HLC every row builds on; logical count 0 unless a row varies it.
private func hlc(_ physicalTime: Int64, logical: Int32 = 0, node nodeID: Int32) -> HLC {
    HLC(physicalTime: physicalTime, logicalCount: logical, nodeID: nodeID)
}

/// Every row of AuditEventRecordTests.
let auditDedupRows: [AuditDedupRow] = [
    AuditDedupRow(name: "a: append, nodeID 1 and 17", path: .append,
                  events: [AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 1)),
                           AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 17))],
                  expectedCount: 2),
    AuditDedupRow(name: "b: appendBatch, nodeID 1 and 17", path: .appendBatch,
                  events: [AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 1)),
                           AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 17))],
                  expectedCount: 2),
    AuditDedupRow(name: "c: appendBatch, same HLC twice", path: .appendBatch,
                  events: [AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 1)),
                           AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 1))],
                  expectedCount: 1),
    AuditDedupRow(name: "d: append, two event IDs, same HLC", path: .append,
                  events: [AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 1)),
                           AuditDedupEvent(slot: 1, hlc: hlc(1000, node: 1))],
                  expectedCount: 2),
    AuditDedupRow(name: "e: append, nodeID 1 and 257", path: .append,
                  events: [AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 1)),
                           AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 257))],
                  expectedCount: 2),
    AuditDedupRow(name: "f: append, physical 1000 and 1000 + 2^40", path: .append,
                  events: [AuditDedupEvent(slot: 0, hlc: hlc(1000, node: 1)),
                           AuditDedupEvent(slot: 0, hlc: hlc(1000 + (1 << 40), node: 1))],
                  expectedCount: 2),
    AuditDedupRow(name: "g: append, logical 0 and 1", path: .append,
                  events: [AuditDedupEvent(slot: 0, hlc: hlc(1000, logical: 0, node: 1)),
                           AuditDedupEvent(slot: 0, hlc: hlc(1000, logical: 1, node: 1))],
                  expectedCount: 2),
]
