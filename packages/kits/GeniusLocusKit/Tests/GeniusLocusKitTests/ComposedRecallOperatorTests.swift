// ComposedRecallOperatorTests.swift
//
// The pure composed-recall operators (ComposedRecall/ComposedRecallOperators.swift)
// against the shared fixture Tests/Conformance/composed_recall_vectors.json,
// plus hand-built cases whose Rust twins pair by name. The Rust twin
// rust/tests/composed_recall_operators.rs runs the same fixture cases from the
// same file; every expectation is an exact ordered list.

import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite("ComposedRecall operators (shared fixture)")
struct ComposedRecallOperatorTests {

    let fixture: ComposedRecallFixture

    init() throws { fixture = try ComposedRecallFixture.load() }

    @Test("order: event time and chain position, both directions")
    func order() {
        for c in fixture.operators.order {
            let out = ComposedRecallOperators.order(
                c.rows.map(fixture.row), key: c.key, tunnels: fixture.tunnels(c.tunnels), newestFirst: c.newest_first)
            #expect(out.map { fixture.key($0.id) } == c.expected, "\(c.name)")
        }
    }

    @Test("split: whole, time gap, chain break, room change")
    func split() {
        for c in fixture.operators.split {
            let units = ComposedRecallOperators.split(
                c.rows.map(fixture.row), rule: c.rule, tunnels: fixture.tunnels(c.tunnels))
            #expect(fixture.keys(units) == c.expected, "\(c.name)")
            for unit in units {
                #expect(unit.firstTime == unit.members.map(\.eventTime).min(), "\(c.name): firstTime")
                #expect(unit.lastTime == unit.members.map(\.eventTime).max(), "\(c.name): lastTime")
                #expect(unit.scores.isEmpty && unit.replacedBy == nil, "\(c.name): a new unit is unscored")
            }
        }
    }

    @Test("split: time gap counts seconds, 59 s keeps, 60 s splits")
    func splitTimeGapCountsSeconds() {
        let start = Date(timeIntervalSince1970: 1_700_000_000)
        let rows = [
            ComposedRow(id: "r0", eventTime: start, wing: "w", room: "r"),
            ComposedRow(id: "r1", eventTime: start.addingTimeInterval(59), wing: "w", room: "r"),
            ComposedRow(id: "r2", eventTime: start.addingTimeInterval(119), wing: "w", room: "r"),
        ]
        // TimeGap splits only when the gap is strictly greater than the bound, in seconds.
        let units = ComposedRecallOperators.split(rows, rule: .timeGap(seconds: 59), tunnels: [])
        #expect(units.map { $0.members.map(\.id) } == [["r0", "r1"], ["r2"]])
    }

    @Test("order units: first or last time, ties by first member id")
    func orderUnits() {
        for c in fixture.operators.order_units {
            let out = ComposedRecallOperators.orderUnits(c.units.map(fixture.unit), by: c.by, newestFirst: c.newest_first)
            #expect(fixture.keys(out) == c.expected, "\(c.name)")
        }
    }

    @Test("score aggregation: max, sum, mean; absent members score 0; other columns kept")
    func scoreUnits() {
        for c in fixture.operators.score_units {
            var input = c.units.map(fixture.unit)
            for i in input.indices { input[i].scores["span"] = 0.25 }
            let scores = Dictionary(uniqueKeysWithValues: c.member_scores.map { (fixture.id($0.key), $0.value) })
            let out = ComposedRecallOperators.scoreUnits(
                input, signal: c.signal, memberScores: scores, aggregate: c.aggregate)
            #expect(out.map { $0.scores[c.signal.rawValue] ?? .nan } == c.expected, "\(c.name)")
            #expect(out.allSatisfy { $0.scores["span"] == 0.25 }, "\(c.name): the other column is untouched")
            #expect(fixture.keys(out) == c.units, "\(c.name): order unchanged")
        }
    }

    @Test("score aggregation: ids compare case-insensitively")
    func scoreUnitsCaseInsensitive() {
        let units = [fixture.unit(["a-s1-1"])]
        let out = ComposedRecallOperators.scoreUnits(
            units, signal: .bm25, memberScores: [fixture.id("a-s1-1").uppercased(): 4.0], aggregate: .max)
        #expect(out[0].scores["bm25"] == 4.0)
    }

    private func thresholdUnits() -> [ComposedUnit] {
        fixture.operators.threshold_units.map { spec in
            var unit = fixture.unit(spec.members)
            unit.scores = spec.scores
            return unit
        }
    }

    @Test("threshold: each op keeps a subset in the original order")
    func threshold() throws {
        let units = thresholdUnits()
        for c in fixture.operators.threshold {
            let out = try ComposedRecallOperators.threshold(units, ops: c.ops, asOf: c.as_of.map(fixture.time))
            #expect(out == c.expected.map { units[$0] }, "\(c.name)")
        }
    }

    @Test("threshold: an absent column or a time window without as_of is refused")
    func thresholdRefusals() {
        let units = thresholdUnits()
        for c in fixture.operators.threshold_refusals {
            let expected: ComposedRecallError = c.error == "timeWindowWithoutAsOf"
                ? .timeWindowWithoutAsOf
                : .absentColumn(signal: ScoreSignal(rawValue: String(c.error.dropFirst("absentColumn:".count)))!)
            #expect(throws: expected, "\(c.name)") {
                _ = try ComposedRecallOperators.threshold(units, ops: c.ops, asOf: c.as_of.map(fixture.time))
            }
        }
    }

    @Test("revisions: supersedes tunnels and superseded lineages mark the replaced unit")
    func revisions() {
        for c in fixture.operators.revisions {
            let rows = c.drawers.map { key in
                ComposedRevisionRow(id: fixture.id(key), lineage: fixture.lineage(key),
                                    stateRaw: ComposedRecallFixture.stateRaw(fixture.drawer(key).state))
            }
            var input = c.units.map(fixture.unit)
            input[0].replacedBy = 7
            let out = ComposedRecallOperators.applyRevisions(
                input, supersedes: fixture.tunnels(c.tunnels), drawers: rows)
            #expect(out.map(\.replacedBy) == c.expected, "\(c.name)")
            #expect(fixture.keys(out) == c.units, "\(c.name): order unchanged")
        }
    }

    @Test("pick: latest, trace, change")
    func pick() {
        for c in fixture.operators.pick {
            let units = zip(fixture.operators.pick_units, c.replaced_by).map { keys, replacedBy in
                var unit = fixture.unit(keys)
                unit.replacedBy = replacedBy
                return unit
            }
            let out = ComposedRecallOperators.pick(units, mode: c.mode, limit: c.limit)
            #expect(out == c.expected.map { units[$0] }, "\(c.name)")
        }
    }

    @Test("parameter enums decode and re-encode in the cross-port Codable shape")
    func codec() throws {
        let raw = try JSONSerialization.jsonObject(with: Data(contentsOf: ComposedRecallFixture.url)) as! [String: Any]
        let samples = (raw["operators"] as! [String: Any])["codec"] as! [[String: Any]]
        #expect(samples.count == 22)
        for sample in samples {
            let (type, value) = sample.first!
            let data = try JSONSerialization.data(withJSONObject: value, options: [.fragmentsAllowed])
            let encoded: Data
            switch type {
            case "sequenceKey": encoded = try JSONEncoder().encode(JSONDecoder().decode(SequenceKey.self, from: data))
            case "splitRule": encoded = try JSONEncoder().encode(JSONDecoder().decode(SplitRule.self, from: data))
            case "unitOrder": encoded = try JSONEncoder().encode(JSONDecoder().decode(UnitOrder.self, from: data))
            case "scoreSignal": encoded = try JSONEncoder().encode(JSONDecoder().decode(ScoreSignal.self, from: data))
            case "scoreAggregate": encoded = try JSONEncoder().encode(JSONDecoder().decode(ScoreAggregate.self, from: data))
            case "unitThreshold": encoded = try JSONEncoder().encode(JSONDecoder().decode(UnitThreshold.self, from: data))
            case "pickMode": encoded = try JSONEncoder().encode(JSONDecoder().decode(PickMode.self, from: data))
            default: Issue.record("unknown codec type \(type)"); continue
            }
            let back = try JSONSerialization.jsonObject(with: encoded, options: [.fragmentsAllowed])
            #expect((back as AnyObject).isEqual(value), "\(type): \(value) re-encoded as \(String(decoding: encoded, as: UTF8.self))")
        }
    }

    @Test("whole seconds: split compares event times floored to whole epoch seconds")
    func wholeSecondsSplit() {
        for c in fixture.operators.whole_seconds.split {
            let units = ComposedRecallOperators.split(c.rows.map(\.row), rule: c.rule, tunnels: [])
            #expect(units.map { $0.members.map(\.id) } == c.expected, "\(c.name)")
        }
    }

    @Test("whole seconds: order by event time compares whole seconds, ties by id")
    func wholeSecondsOrder() {
        for c in fixture.operators.whole_seconds.order {
            let out = ComposedRecallOperators.order(
                c.rows.map(\.row), key: .eventTime, tunnels: [], newestFirst: c.newest_first)
            #expect(out.map(\.id) == c.expected, "\(c.name)")
        }
    }

    @Test("whole seconds: order units compares whole seconds, ties by first member id")
    func wholeSecondsOrderUnits() {
        for c in fixture.operators.whole_seconds.order_units {
            let out = ComposedRecallOperators.orderUnits(
                c.units.map(ComposedRecallFixture.unit), by: c.by, newestFirst: c.newest_first)
            #expect(out.map { $0.members.map(\.id) } == c.expected, "\(c.name)")
        }
    }

    @Test("whole seconds: time window and last units compare whole seconds")
    func wholeSecondsThreshold() throws {
        for c in fixture.operators.whole_seconds.threshold {
            let units = c.units.map(ComposedRecallFixture.unit)
            let out = try ComposedRecallOperators.threshold(units, ops: c.ops, asOf: c.asOf)
            #expect(out == c.expected.map { units[$0] }, "\(c.name)")
        }
    }

    @Test("whole seconds: a unit's first and last times are floored member times")
    func wholeSecondsUnitTimes() {
        let rows = [ComposedRow(id: "a", eventTime: Date(timeIntervalSince1970: -0.5), wing: "w", room: "r"),
                    ComposedRow(id: "b", eventTime: Date(timeIntervalSince1970: 60.5), wing: "w", room: "r")]
        let unit = ComposedUnit(members: rows)
        // -0.5 s floors toward minus infinity to second -1; 60.5 s to second 60.
        #expect(unit.firstTime == Date(timeIntervalSince1970: -1))
        #expect(unit.lastTime == Date(timeIntervalSince1970: 60))
    }

    @Test("the chain-walk ceiling is the recall pool ceiling")
    func ceiling() {
        #expect(ComposedRecallOperators.chainWalkCeiling == GeniusLocusKit.recallPoolCeiling)
        #expect(ComposedRecallOperators.factSeedDepth == 10 && ComposedRecallOperators.factMatchesPerFact == 10)
    }
}
