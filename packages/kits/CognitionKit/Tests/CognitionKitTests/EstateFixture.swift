// EstateFixture.swift
//
// The GLK Part 2 composed-recall fixture ComposedRecallTests seeds its estate
// from (GeniusLocusKit/Tests/Conformance/composed_recall_vectors.json).

import Foundation
@testable import LocusKit
@testable import CognitionKit
@testable import GeniusLocusKit

/// The parts of the GLK Part 2 fixture the estate is built from.
struct EstateFixture: Decodable {
    struct Row: Decodable { let index: UInt32; let int8: [Int8]; let scale: Float }
    struct DrawerSpec: Decodable {
        let key: String; let id: String; let wing: String; let room: String; let offset: Int
        let content: String; let state: String; let lineage_of: String?; let sensitivity: String
        let span_indexed: Bool; let rows: [Row]
    }
    struct TunnelSpec: Decodable {
        let id: String; let kind: String; let source: String; let target: String; let offset: Int
        let tombstoned: Bool
    }
    struct FactSpec: Decodable {
        let id: String; let subject: String; let predicate: String; let object: String
        let search_projection: String; let rows: [Row]
    }
    struct Verbs: Decodable { let span_query_vector: [Float] }

    let base_time: Int
    let model_id: String
    let model_version: String
    let dim: Int
    let drawers: [DrawerSpec]
    let tunnels: [TunnelSpec]
    let facts: [FactSpec]
    let verbs: Verbs

    static func load() throws -> EstateFixture {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // CognitionKitTests
            .deletingLastPathComponent()   // Tests
            .deletingLastPathComponent()   // CognitionKit
            .deletingLastPathComponent()   // kits
            .appendingPathComponent("GeniusLocusKit/Tests/Conformance/composed_recall_vectors.json")
        return try JSONDecoder().decode(EstateFixture.self, from: Data(contentsOf: url))
    }

    func drawer(_ key: String) -> DrawerSpec { drawers.first { $0.key == key }! }
    func id(_ key: String) -> String { drawers.first { $0.key == key }?.id ?? key }
    func key(_ id: String) -> String { drawers.first { $0.id.lowercased() == id.lowercased() }?.key ?? id }
    func time(_ offset: Int) -> Date { Date(timeIntervalSince1970: TimeInterval(base_time + offset)) }

    static func kind(_ name: String) -> TunnelKind {
        switch name {
        case "parent": return .parent
        case "respondsTo": return .respondsTo
        case "supersedes": return .supersedes
        case "references": return .references
        default: fatalError("unknown tunnel kind \(name)")
        }
    }
}
