// VectorRunner+Observations.swift
// VectorRunner: the observation consumers that pop and assert each expected observation.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

extension VectorRunner {
    // MARK: - Observation consumers

    func consumeCaptured(_ obs: inout [Observation], drawer: Drawer, caseID: String) {
        guard !obs.isEmpty, case .captured(_, let ec, _, let eu, let esa) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected captured observation")
            return
        }
        #expect(drawer.content == ec, "case \(caseID): content")
        #expect(drawer.udcCode == eu, "case \(caseID): udc")
        #expect((drawer.state == .active) == esa, "case \(caseID): state.active")
    }

    func consumePeeked(_ obs: inout [Observation], found: Drawer?, caseID: String) {
        guard !obs.isEmpty, case .peeked(_, let expectFound, let ec, let esa) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected peeked observation")
            return
        }
        #expect((found != nil) == expectFound, "case \(caseID): peek found")
        if let f = found {
            if let ec = ec { #expect(f.content == ec, "case \(caseID): peek content") }
            if let esa = esa { #expect((f.state == .active) == esa, "case \(caseID): peek state.active") }
        }
    }

    func consumeWithdrew(_ obs: inout [Observation], caseID: String) {
        guard !obs.isEmpty, case .withdrew = obs.removeFirst() else {
            Issue.record("case \(caseID): expected withdrew observation")
            return
        }
    }

    func consumeRecalled(_ obs: inout [Observation], rows: [Drawer], caseID: String) {
        guard !obs.isEmpty, case .recalled(let ec, let efc) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected recalled observation")
            return
        }
        #expect(rows.count == ec, "case \(caseID): recall count")
        if let efc = efc, let first = rows.first {
            #expect(first.content == efc, "case \(caseID): recall first content")
        }
    }

    func consumeRecallPaged(_ obs: inout [Observation], rows: [Drawer], caseID: String) {
        guard !obs.isEmpty, case .recallPaged(let et, let contents) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected recallPaged observation")
            return
        }
        #expect(rows.count == et, "case \(caseID): recallPaged total")
        #expect(rows.map { $0.content } == contents, "case \(caseID): recallPaged contents")
    }

    func consumeTunnelAdded(_ obs: inout [Observation], id: String, caseID: String) {
        guard !obs.isEmpty, case .tunnelAdded(let eid) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected tunnelAdded observation")
            return
        }
        #expect(id == eid, "case \(caseID): tunnel id")
    }

    func consumeTraversed(_ obs: inout [Observation], ids: [String], caseID: String) {
        guard !obs.isEmpty, case .traversed(let eids) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected traversed observation")
            return
        }
        #expect(ids == eids, "case \(caseID): traversal ids")
    }

    func consumeKGFactAdded(_ obs: inout [Observation], id: String, caseID: String) {
        guard !obs.isEmpty, case .kgFactAdded(let eid) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected kgFactAdded observation")
            return
        }
        #expect(id == eid, "case \(caseID): kg fact id")
    }

    func consumeKGFactList(_ obs: inout [Observation], ids: [String], caseID: String) {
        guard !obs.isEmpty, case .kgFactList(let eids) = obs.removeFirst() else {
            Issue.record("case \(caseID): expected kgFactList observation")
            return
        }
        #expect(ids == eids, "case \(caseID): kg fact list ids")
    }
}
