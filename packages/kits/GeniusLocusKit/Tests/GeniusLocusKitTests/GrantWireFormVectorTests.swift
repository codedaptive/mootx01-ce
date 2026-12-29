import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// Grant wire-form vectors, read from the shared
/// `Tests/Conformance/grant_wire_form_vectors.json`.
///
/// Both ports write exactly the vector bytes for every scope and lifetime,
/// read them back to the same value, and refuse the pre-1.17 forms with the
/// shared fix-it (the upgrade fix-it below format 1.17, the re-issue fix-it
/// naming the grant from 1.17) and every other non-form as corrupt. The
/// 1.16 → 1.17 hop that converts the legacy forms is tested in
/// `GrantWireFormMigrationTests`.
@Suite("Grant wire form vectors (R-42)")
struct GrantWireFormVectorTests {

    struct Vectors: Decodable {
        struct Scope: Decodable { let `case`: String; let value: String?; let json: String }
        struct Lifetime: Decodable {
            let `case`: String
            let deadline_epoch_ms: Int64?
            let seconds: Int?
            let json: String
            let signing_token: String
        }
        struct Legacy: Decodable { let column: String; let form: String; let json: String; let converted: String }
        struct Refused: Decodable { let column: String; let json: String }
        let format_version: String
        let fix_it: [String: String]
        let unconverted_fix_it: [String: String]
        let scopes: [Scope]
        let lifetimes: [Lifetime]
        let legacy: [Legacy]
        let refused: [Refused]
    }

    static func load() throws -> Vectors {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/grant_wire_form_vectors.json")
        return try JSONDecoder().decode(Vectors.self, from: Data(contentsOf: url))
    }

    /// The instant the PersistenceKit codec reads for `ms`, built independently
    /// of the codec: whole reference-date seconds plus `ms / 1000`.
    static func instant(epochMilliseconds ms: Int64) -> Date {
        let seconds = ms >= 0 ? ms / 1000 : (ms - 999) / 1000
        return Date(timeIntervalSinceReferenceDate: Double(seconds - 978_307_200) + Double(ms - seconds * 1000) / 1000)
    }

    static func scope(_ v: Vectors.Scope) throws -> GrantScope {
        switch v.case {
        case "wholeEstate": return .wholeEstate
        case "wing": return .wing(try #require(v.value))
        case "room": return .room(try #require(v.value))
        case "latticeSubtree": return .latticeSubtree(udcCode: try #require(v.value))
        case "singleRow":
            let text = try #require(v.value)
            return .singleRow(try #require(UUID(uuidString: text)))
        default: Issue.record("unknown scope case \(v.case)"); return .wholeEstate
        }
    }

    static func lifetime(_ v: Vectors.Lifetime) throws -> GrantLifetime {
        switch v.case {
        case "permanent": return .permanent
        case "until": return .until(instant(epochMilliseconds: try #require(v.deadline_epoch_ms)))
        case "decayWindow": return .decayWindow(seconds: try #require(v.seconds))
        default: Issue.record("unknown lifetime case \(v.case)"); return .permanent
        }
    }

    @Test("grant wire form: the vectors name format 1.17, the format that fixed the wire form")
    func formatVersion() throws {
        // Later formats keep the wire form 1.17 fixed.
        #expect(try Self.load().format_version == EstateFormatVersion.v1_17.description)
        #expect(EstateFormatVersion.current >= .v1_17)
    }

    @Test("grant wire form: every scope writes the vector bytes and reads them back")
    func scopes() throws {
        for v in try Self.load().scopes {
            let scope = try Self.scope(v)
            #expect(GrantWireForm.json(scope) == v.json, "\(v.case) writes the shared bytes")
            #expect(try GrantWireForm.scope(fromColumn: v.json) == scope, "\(v.case) reads back")
            // The Codable conformance (used by tools reading the column) reads
            // and writes the same form, in whatever key order JSONEncoder picks.
            let encoded = try JSONEncoder().encode(scope)
            #expect(try JSONDecoder().decode(GrantScope.self, from: encoded) == scope)
        }
    }

    @Test("grant wire form: every lifetime writes the vector bytes, reads them back and keeps its signing token")
    func lifetimes() throws {
        for v in try Self.load().lifetimes {
            let lifetime = try Self.lifetime(v)
            #expect(GrantWireForm.json(lifetime) == v.json, "\(v.json) writes the shared bytes")
            let read = try GrantWireForm.lifetime(fromColumn: v.json)
            #expect(read == lifetime, "\(v.json) reads back to the same instant")
            #expect(read.signingToken == v.signing_token, "\(v.json) signs as \(v.signing_token)")
            let encoded = try JSONEncoder().encode(lifetime)
            #expect(try JSONDecoder().decode(GrantLifetime.self, from: encoded) == lifetime)
        }
    }

    @Test("grant wire form: a deadline between milliseconds is written at the stored millisecond")
    func subMillisecondDeadline() throws {
        let deadline = Date(timeIntervalSinceReferenceDate: 801_964_900.123_456_7)
        #expect(GrantWireForm.json(.until(deadline)) == #"{"type":"until","deadline":"2026-06-01T00:01:40.123Z"}"#)
        #expect(try GrantWireForm.lifetime(fromColumn: GrantWireForm.json(.until(deadline)))
                == .until(Grant.storedInstant(deadline)))
    }

    @Test("grant wire form: every pre-1.17 form is refused with the fix-it naming mootx01 upgrade")
    func legacyRefused() throws {
        let vectors = try Self.load()
        for v in vectors.legacy {
            let error = #expect(throws: GrantError.self, "\(v.json) is refused") {
                if v.column == "scope_json" { _ = try GrantWireForm.scope(fromColumn: v.json) }
                else { _ = try GrantWireForm.lifetime(fromColumn: v.json) }
            }
            #expect(error == .legacyWireForm(column: v.column))
            #expect(error?.errorDescription == vectors.fix_it[v.column])
            #expect(error?.errorDescription?.contains("`mootx01 upgrade`") == true)
        }
    }

    @Test("grant wire form: every non-form is refused as corrupt, not as legacy")
    func corruptRefused() throws {
        for v in try Self.load().refused {
            #expect(throws: DecodingError.self, "\(v.json) is refused as corrupt") {
                if v.column == "scope_json" { _ = try GrantWireForm.scope(fromColumn: v.json) }
                else { _ = try GrantWireForm.lifetime(fromColumn: v.json) }
            }
        }
    }

    static func grant(scope: GrantScope, lifetime: GrantLifetime) -> Grant {
        Grant(id: UUID(), granteeEstateID: UUID(), scope: scope, contentLevel: 2, lifetime: lifetime,
              custodyMode: .mediated, reSharePermission: .none, inferenceRemainingBudget: 1.0,
              issuedAt: Self.instant(epochMilliseconds: 1_780_272_000_000), signature: Data([1, 2, 3]))
    }

    static func rawColumn(_ storage: any Storage, _ id: UUID, _ column: String) async throws -> TypedValue? {
        try await storage.rowStore.query(table: "grants", where: .idEq(Column(table: "grants", name: "id"), id))
            .first?[column]
    }

    @Test("grant wire form: the grant store writes the vector bytes and reads the grant back unchanged")
    func storeWritesVectorBytes() async throws {
        let vectors = try Self.load()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = try await GrantStore(storage: storage)
        for (s, l) in zip(vectors.scopes, vectors.lifetimes + vectors.lifetimes) {
            let grant = Self.grant(scope: try Self.scope(s), lifetime: try Self.lifetime(l))
            try await store.insert(grant)
            #expect(try await Self.rawColumn(storage, grant.id, "scope_json") == .text(s.json))
            #expect(try await Self.rawColumn(storage, grant.id, "lifetime_json") == .text(l.json))
            let read = try #require(try await store.get(id: grant.id)).grant
            #expect(read == grant)
            #expect(read.signingPayload == grant.signingPayload, "the signed bytes survive the round trip")
        }
    }

    @Test("grant wire form: a stored grant in a pre-1.17 form is refused at read with the fix-it")
    func storeRefusesLegacyRow() async throws {
        let vectors = try Self.load()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = try await GrantStore(storage: storage)
        for v in vectors.legacy {
            let grant = Self.grant(scope: .wholeEstate, lifetime: .permanent)
            try await store.insert(grant)
            _ = try await storage.rowStore.update(table: "grants", values: [v.column: .text(v.json)],
                                                  where: .idEq(Column(table: "grants", name: "id"), grant.id))
            let error = await #expect(throws: GrantError.self, "\(v.json) is refused at get") {
                _ = try await store.get(id: grant.id)
            }
            #expect(error == .legacyWireForm(column: v.column))
            await #expect(throws: GrantError.legacyWireForm(column: v.column), "and at active()") {
                _ = try await store.active()
            }
            _ = try await storage.rowStore.delete(table: "grants",
                                                  where: .idEq(Column(table: "grants", name: "id"), grant.id))
        }
    }

    @Test("grant wire form: the unconverted fix-it is the vector text")
    func unconvertedFixItIsTheVectorText() throws {
        let pinned = try Self.load().unconverted_fix_it
        let idText = try #require(pinned["id"])
        let id = try #require(UUID(uuidString: idText))
        for column in ["scope_json", "lifetime_json"] {
            let fixIt = GrantWireForm.unconvertedFixIt(id: id, column: column)
            #expect(fixIt == pinned[column])
            #expect(GrantError.unconvertedWireForm(id: id, column: column).errorDescription == fixIt)
            #expect(fixIt.contains(id.uuidString.lowercased()) && fixIt.contains("re-issue"))
            #expect(!fixIt.contains("run `mootx01 upgrade`"))
        }
    }

    /// Every legacy vector stored as one grant's `column` on an estate stamped
    /// at `stamp`, and the refusals the store's `get`, `active` and `expired`
    /// throw for it.
    static func refusals(onAnEstateAt stamp: EstateFormatVersion) async throws
        -> [(id: UUID, column: String, refused: [GrantError?])]
    {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = try await GrantStore(storage: storage)
        try await EstateFormatStore(storage: storage).stamp(stamp, now: Self.instant(epochMilliseconds: 1_780_272_000_000))
        var out: [(id: UUID, column: String, refused: [GrantError?])] = []
        for v in try Self.load().legacy {
            let grant = Self.grant(scope: .wholeEstate, lifetime: .permanent)
            try await store.insert(grant)
            let row: StoragePredicate = .idEq(Column(table: "grants", name: "id"), grant.id)
            _ = try await storage.rowStore.update(table: "grants", values: [v.column: .text(v.json)], where: row)
            let atGet = await #expect(throws: GrantError.self) { _ = try await store.get(id: grant.id) }
            let atActive = await #expect(throws: GrantError.self) { _ = try await store.active() }
            let atExpired = await #expect(throws: GrantError.self) {
                _ = try await store.expired(before: Self.instant(epochMilliseconds: 1_780_272_000_000))
            }
            out.append((grant.id, v.column, [atGet, atActive, atExpired]))
            _ = try await storage.rowStore.delete(table: "grants", where: row)
        }
        return out
    }

    @Test("grant wire form: a pre-1.17 form on a 1.17 estate is refused with the re-issue fix-it")
    func storeRefusesLegacyRowOnACurrentEstateWithTheReissueFixIt() async throws {
        for stamp in [EstateFormatVersion.v1_17, EstateFormatVersion.v1_18, EstateFormatVersion.current] {
            let refusals = try await Self.refusals(onAnEstateAt: stamp)
            #expect(!refusals.isEmpty)
            for r in refusals {
                let expected = GrantError.unconvertedWireForm(id: r.id, column: r.column)
                #expect(r.refused == [expected, expected, expected], "\(stamp) \(r.column)")
                #expect(r.refused.first??.errorDescription == GrantWireForm.unconvertedFixIt(id: r.id, column: r.column))
            }
        }
    }

    @Test("grant wire form: a pre-1.17 form on a 1.16 estate keeps the upgrade fix-it")
    func storeRefusesLegacyRowOnA1_16EstateWithTheUpgradeFixIt() async throws {
        let refusals = try await Self.refusals(onAnEstateAt: .v1_16)
        #expect(!refusals.isEmpty)
        for r in refusals {
            let expected = GrantError.legacyWireForm(column: r.column)
            #expect(r.refused == [expected, expected, expected], "\(r.column)")
        }
    }
}
