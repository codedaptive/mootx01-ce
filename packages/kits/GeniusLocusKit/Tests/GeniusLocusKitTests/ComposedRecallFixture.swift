// ComposedRecallFixture.swift
//
// The shared composed-recall fixture (Tests/Conformance/composed_recall_vectors.json),
// decoded for ComposedRecallOperatorTests and ComposedRecallVerbTests. The
// Rust twins (rust/tests/composed_recall_operators.rs and
// composed_recall_verbs.rs) read the same file unchanged. Enum parameters in
// the file are in the cross-port Codable shape and decode straight into the
// GLK types; drawers carry fixed ids, so every tie by id is pinned.

import Foundation
import LocusKit
@testable import GeniusLocusKit

struct ComposedRecallFixture: Decodable {

    struct Row: Decodable { let index: UInt32; let int8: [Int8]; let scale: Float }

    struct DrawerSpec: Decodable {
        let key: String
        let id: String
        let wing: String
        let room: String
        let offset: Int
        let content: String
        let state: String
        let lineage_of: String?
        let sensitivity: String
        let span_indexed: Bool
        let rows: [Row]
    }

    struct TunnelSpec: Decodable {
        let id: String
        let kind: String
        let source: String
        let target: String
        let offset: Int
        let tombstoned: Bool
    }

    struct FactSpec: Decodable {
        let id: String
        let subject: String
        let predicate: String
        let object: String
        let search_projection: String
        let rows: [Row]
    }

    /// An operator case's own tunnel: ends named by drawer key (a key that
    /// names no drawer is used as the id itself).
    struct EdgeSpec: Decodable { let kind: String; let source: String; let target: String }

    struct OrderCase: Decodable {
        let name: String; let rows: [String]; let key: SequenceKey; let tunnels: [EdgeSpec]
        let newest_first: Bool; let expected: [String]
    }
    struct SplitCase: Decodable {
        let name: String; let rows: [String]; let rule: SplitRule; let tunnels: [EdgeSpec]; let expected: [[String]]
    }
    struct OrderUnitsCase: Decodable {
        let name: String; let units: [[String]]; let by: UnitOrder; let newest_first: Bool; let expected: [[String]]
    }
    struct ScoreCase: Decodable {
        let name: String; let units: [[String]]; let signal: ScoreSignal
        let member_scores: [String: Double]; let aggregate: ScoreAggregate; let expected: [Double]
    }
    struct ThresholdUnit: Decodable { let members: [String]; let scores: [String: Double] }
    struct ThresholdCase: Decodable {
        let name: String; let ops: [UnitThreshold]; let as_of: Int?; let expected: [Int]
    }
    struct RefusalCase: Decodable {
        let name: String; let ops: [UnitThreshold]; let as_of: Int?; let error: String
    }
    struct RevisionCase: Decodable {
        let name: String; let units: [[String]]; let tunnels: [EdgeSpec]; let drawers: [String]; let expected: [Int?]
    }
    struct PickCase: Decodable {
        let name: String; let replaced_by: [Int?]; let mode: PickMode; let limit: Int; let expected: [Int]
    }
    /// A `whole_seconds` row: an id and an epoch-millisecond event time.
    struct MsRow: Decodable {
        let id: String; let event_time_ms: Int
        /// The row at `event_time_ms` / 1000 seconds, unfloored, in wing and room "whole-seconds".
        var row: ComposedRow {
            ComposedRow(id: id, eventTime: Date(timeIntervalSince1970: Double(event_time_ms) / 1000),
                        wing: "whole-seconds", room: "whole-seconds")
        }
    }
    struct MsSplitCase: Decodable { let name: String; let rows: [MsRow]; let rule: SplitRule; let expected: [[String]] }
    struct MsOrderCase: Decodable { let name: String; let rows: [MsRow]; let newest_first: Bool; let expected: [String] }
    struct MsOrderUnitsCase: Decodable {
        let name: String; let units: [[MsRow]]; let by: UnitOrder; let newest_first: Bool; let expected: [[String]]
    }
    struct MsThresholdCase: Decodable {
        let name: String; let units: [[MsRow]]; let ops: [UnitThreshold]; let as_of_ms: Int?; let expected: [Int]
        /// `as_of_ms` as a Date, or nil.
        var asOf: Date? { as_of_ms.map { Date(timeIntervalSince1970: Double($0) / 1000) } }
    }
    /// Cases whose event times disagree raw and floored to whole epoch seconds.
    struct WholeSeconds: Decodable {
        let split: [MsSplitCase]
        let order: [MsOrderCase]
        let order_units: [MsOrderUnitsCase]
        let threshold: [MsThresholdCase]
    }
    struct Operators: Decodable {
        let whole_seconds: WholeSeconds
        let order: [OrderCase]
        let split: [SplitCase]
        let order_units: [OrderUnitsCase]
        let score_units: [ScoreCase]
        let threshold_units: [ThresholdUnit]
        let threshold: [ThresholdCase]
        let threshold_refusals: [RefusalCase]
        let revisions: [RevisionCase]
        let pick_units: [[String]]
        let pick: [PickCase]
    }

    struct ChainWalkCase: Decodable {
        let name: String; let anchors: [String]; let kinds: [Int]; let direction: String
        let depth: Int; let ceiling: Int; let expected: [String]
    }
    struct FilterSpec: Decodable { let event_before: Int?; let event_after: Int? }
    struct BoundRow: Decodable, Equatable { let key: String; let offset: Int; let wing: String; let room: String }
    struct BoundCase: Decodable {
        let name: String; let ids: [String]; let filter: FilterSpec; let expected: [BoundRow]?
    }
    struct AmongCase: Decodable { let name: String; let ids: [String]; let kinds: [Int]; let expected: [String] }
    struct SpanScores: Decodable { let ids: [String]; let expected: [String: Double] }
    struct VerbScoreCase: Decodable {
        let signal: ScoreSignal; let units: [[String]]; let aggregate: ScoreAggregate; let expected: [Double]?
    }
    struct RevisionVerbCase: Decodable { let units: [[String]]; let expected: [Int?] }
    struct HydratedUnit: Decodable { let bodies: [String]; let cut: String? }
    struct HydrateCase: Decodable {
        let units: [[String]]; let budget_chars: Int; let expected: [HydratedUnit]; let withheld: Int
    }
    struct Verbs: Decodable {
        let chain_walk: [ChainWalkCase]
        let bound_rows: [BoundCase]
        let tunnels_among: [AmongCase]
        let query: String
        let span_query_vector: [Float]
        let span_scores: SpanScores
        let score_units: [VerbScoreCase]
        let apply_revisions: [RevisionVerbCase]
        let hydrate: HydrateCase
    }

    let base_time: Int
    let model_id: String
    let model_version: String
    let dim: Int
    let drawers: [DrawerSpec]
    let tunnels: [TunnelSpec]
    let facts: [FactSpec]
    let operators: Operators
    let verbs: Verbs

    static let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .appendingPathComponent("Conformance")
        .appendingPathComponent("composed_recall_vectors.json")

    static func load() throws -> ComposedRecallFixture {
        try JSONDecoder().decode(ComposedRecallFixture.self, from: Data(contentsOf: url))
    }

    func drawer(_ key: String) -> DrawerSpec { drawers.first { $0.key == key }! }

    /// The drawer id a key names, or the key itself for an end outside the fixture.
    func id(_ key: String) -> String { drawers.first { $0.key == key }?.id ?? key }

    /// The fixture key of a drawer id (case-insensitive), or the id itself.
    func key(_ id: String) -> String { drawers.first { $0.id.lowercased() == id.lowercased() }?.key ?? id }

    func time(_ offset: Int) -> Date { Date(timeIntervalSince1970: TimeInterval(base_time + offset)) }

    func row(_ key: String) -> ComposedRow {
        let d = drawer(key)
        return ComposedRow(id: d.id, eventTime: time(d.offset), wing: d.wing, room: d.room)
    }

    func unit(_ keys: [String]) -> ComposedUnit { ComposedUnit(members: keys.map(row)) }

    static func kind(_ name: String) -> TunnelKind {
        switch name {
        case "parent": return .parent
        case "respondsTo": return .respondsTo
        case "supersedes": return .supersedes
        case "references": return .references
        default: fatalError("unknown tunnel kind \(name)")
        }
    }

    /// An operator case's tunnels as `Tunnel` values (ids `edge-0`, `edge-1`, ...).
    func tunnels(_ edges: [EdgeSpec]) -> [Tunnel] {
        edges.enumerated().map { index, edge in
            Tunnel(id: "edge-\(index)", sourceWing: "", sourceRoom: "", sourceDrawerId: id(edge.source),
                   targetWing: "", targetRoom: "", targetDrawerId: id(edge.target), label: "",
                   kind: Self.kind(edge.kind), addedBy: "composed-fixture", filedAt: time(0))
        }
    }

    /// The fixture's lineage for a drawer: its own id, or the id of the
    /// drawer its lineage continues.
    func lineage(_ key: String) -> String { id(drawer(key).lineage_of ?? key).lowercased() }

    static func stateRaw(_ state: String) -> Int {
        switch state {
        case "active": return State.active.rawValue
        case "superseded": return State.superseded.rawValue
        default: fatalError("unknown state \(state)")
        }
    }

    /// A unit over `whole_seconds` rows.
    static func unit(_ rows: [MsRow]) -> ComposedUnit { ComposedUnit(members: rows.map(\.row)) }

    /// Unit member keys, for comparing against the fixture.
    func keys(_ units: [ComposedUnit]) -> [[String]] { units.map { $0.members.map { key($0.id) } } }
}
