import CryptoKit
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

// Shared setup for the GrantWireFormMigrationTests suite: the shared wire-form vectors, the
// pre-1.17 Swift and Rust writers, the SQLite storage and scratch path, and the grant row helpers.
// The chain estate and the signature hop round are in GrantWireFormMigrationTestsSupport+Hop.swift.

extension GrantWireFormMigrationTests {
    struct Vectors: Decodable {
        struct Form: Decodable { let json: String }
        struct Legacy: Decodable { let column: String; let json: String; let converted: String; let signing_token: String? }
        struct Refused: Decodable { let column: String; let json: String }
        let fix_it: [String: String]
        let scopes: [Form]
        let lifetimes: [Form]
        let legacy: [Legacy]
        let refused: [Refused]
    }

    static func vectors() throws -> Vectors {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/grant_wire_form_vectors.json")
        return try JSONDecoder().decode(Vectors.self, from: Data(contentsOf: url))
    }

    /// The pre-1.17 Swift writer: `GrantScope` and `GrantLifetime` with their
    /// synthesized `Codable`, encoded by a default `JSONEncoder`.
    enum OldScope: Encodable {
        case wholeEstate
        case wing(String)
        case room(String)
        case latticeSubtree(udcCode: String)
        case singleRow(UUID)
    }

    enum OldLifetime: Encodable {
        case permanent
        case until(Date)
        case decayWindow(seconds: Int)
    }

    static func oldJSON(_ value: some Encodable) throws -> String {
        String(decoding: try JSONEncoder().encode(value), as: UTF8.self)
    }

    /// The pre-1.17 Rust writer's `until` lifetime: the deadline as Unix
    /// seconds on the stored millisecond, printed as the shortest round-trip
    /// decimal (serde_json's form, and Swift's `description`).
    static func oldRustUntil(_ deadline: Date) -> String {
        let unix = Double(ISO8601.epochMilliseconds(from: deadline)) / 1000
        return #"{"type":"until","deadline":"# + "\(unix)}"
    }

    func sqlite(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
    }

    func temporaryURL() throws -> (directory: URL, url: URL) {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return (directory, directory.appendingPathComponent("estate.sqlite"))
    }

    private static func idPredicate(_ id: UUID) -> StoragePredicate {
        .idEq(Column(table: "grants", name: "id"), id)
    }

    /// Overwrite a stored grant's JSON columns, as a pre-1.17 writer left them.
    static func setColumns(_ storage: any Storage, _ id: UUID, scope: String, lifetime: String) async throws {
        let written = try await storage.rowStore.update(table: "grants",
            values: ["scope_json": .text(scope), "lifetime_json": .text(lifetime)], where: idPredicate(id))
        #expect(written == 1)
    }

    /// `[scope_json, lifetime_json]` as stored.
    static func columns(_ storage: any Storage, _ id: UUID) async throws -> [String] {
        let row = try #require(try await storage.rowStore.query(table: "grants", where: idPredicate(id)).first)
        guard case .text(let scope)? = row["scope_json"], case .text(let lifetime)? = row["lifetime_json"] else {
            Issue.record("grant \(id) JSON columns are not text"); return []
        }
        return [scope, lifetime]
    }

    static func grant(scope: GrantScope, lifetime: GrantLifetime, issuedAt: Date) -> Grant {
        Grant(id: UUID(), granteeEstateID: UUID(), scope: scope, contentLevel: 2, lifetime: lifetime,
              custodyMode: .handedOver, reSharePermission: .none, inferenceRemainingBudget: 1.0,
              issuedAt: issuedAt, signature: Data())
    }
}
