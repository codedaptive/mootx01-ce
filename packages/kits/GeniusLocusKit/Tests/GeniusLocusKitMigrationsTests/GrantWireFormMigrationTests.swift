import CryptoKit
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

/// The 1.16 → 1.17 grant wire-form hop.
///
/// The conversions are pinned by the `legacy` cases of the shared vectors
/// (`Tests/Conformance/grant_wire_form_vectors.json`). The signature tests sign
/// a grant the way `issueGrant` does, store it in each pre-1.17 form, run the
/// hop and verify the signature over the grant read back; the federation test
/// does the same through `issueGrant` and `federatedRecall`.
@Suite("1.16 → 1.17 grant wire-form migration (R-42)", .serialized)
struct GrantWireFormMigrationTests {
    let now = Date(timeIntervalSince1970: 1_790_300_000)

    @Test("every legacy vector converts to its vector bytes and keeps its signing token")
    func legacyVectorsConvert() throws {
        for v in try Self.vectors().legacy {
            let converted = v.column == "scope_json"
                ? GrantWireFormMigration.convertedScope(v.json) : GrantWireFormMigration.convertedLifetime(v.json)
            #expect(converted == v.converted, "\(v.json)")
            if let token = v.signing_token {
                let lifetime = try JSONDecoder().decode(GrantLifetime.self, from: Data(v.converted.utf8))
                #expect(lifetime.signingToken == token, "\(v.json)")
            }
        }
    }

    @Test("every new-form vector is left byte for byte, and every refused vector is not converted")
    func newAndRefusedVectors() throws {
        let vectors = try Self.vectors()
        for v in vectors.scopes { #expect(GrantWireFormMigration.convertedScope(v.json) == v.json) }
        for v in vectors.lifetimes { #expect(GrantWireFormMigration.convertedLifetime(v.json) == v.json) }
        for v in vectors.refused {
            let converted = v.column == "scope_json"
                ? GrantWireFormMigration.convertedScope(v.json) : GrantWireFormMigration.convertedLifetime(v.json)
            #expect(converted == nil, "\(v.json)")
        }
    }

    @Test("a format 1.16 estate converts every legacy row, leaves the rest and stamps 1.17 once")
    func convertsOnce() async throws {
        let vectors = try Self.vectors()
        let (directory, url) = try temporaryURL()
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try sqlite(url)
        let store = try await GrantStore(storage: storage)
        try await EstateFormatStore(storage: storage).stamp(.v1_16, now: now)
        let issuedAt = try #require(ISO8601.date(from: "2026-06-01T00:00:00.000Z"))
        let newScope = #"{"type":"wholeEstate"}"#, newLifetime = #"{"type":"permanent"}"#
        var legacy: [(UUID, Vectors.Legacy)] = []
        for v in vectors.legacy {
            let g = Self.grant(scope: .wholeEstate, lifetime: .permanent, issuedAt: issuedAt)
            try await store.insert(g)
            try await Self.setColumns(storage, g.id, scope: v.column == "scope_json" ? v.json : newScope,
                                      lifetime: v.column == "scope_json" ? newLifetime : v.json)
            // Refused at read before the hop, with the fix-it naming `mootx01 upgrade`.
            await #expect(throws: GrantError.legacyWireForm(column: v.column), "\(v.json)") {
                _ = try await store.get(id: g.id)
            }
            legacy.append((g.id, v))
        }
        let current = Self.grant(scope: .wing("study"), lifetime: .decayWindow(seconds: 60), issuedAt: issuedAt)
        try await store.insert(current)
        let currentColumns = try await Self.columns(storage, current.id)
        let corrupt = Self.grant(scope: .wholeEstate, lifetime: .permanent, issuedAt: issuedAt)
        try await store.insert(corrupt)
        try await Self.setColumns(storage, corrupt.id, scope: "not json", lifetime: #"{"until":{"_0":1}}"#)
        // Legacy-shaped but not convertible: refused at read with the fix-it,
        // so the hop must name it rather than leave it silent.
        let stuck = Self.grant(scope: .wholeEstate, lifetime: .permanent, issuedAt: issuedAt)
        try await store.insert(stuck)
        try await Self.setColumns(storage, stuck.id, scope: #"{"singleRow":{"_0":"not-a-uuid"}}"#,
                                  lifetime: #"{"type":"permanent"}"#)

        let report = try await GrantWireFormMigration.run(storage: storage, now: now)
        #expect(report.converted == legacy.count)
        #expect(Set(report.unreadableIDs) == [corrupt.id.uuidString, stuck.id.uuidString],
                "every row the hop cannot convert is named by id")
        await storage.close()

        // A fresh storage reads the file as written.
        let reopened = try sqlite(url)
        let reader = try await GrantStore(storage: reopened)
        #expect(try await EstateFormatStore(storage: reopened).readIfPresent() == .v1_17)
        for (id, v) in legacy {
            let stored = try await Self.columns(reopened, id)
            #expect(stored[v.column == "scope_json" ? 0 : 1] == v.converted, "\(v.json)")
            #expect(try await reader.get(id: id) != nil, "\(v.json)")
        }
        let after = try await Self.columns(reopened, current.id)
        #expect(after == currentColumns, "a row already in the new form is untouched")
        let untouched = try await Self.columns(reopened, corrupt.id)
        #expect(untouched == ["not json", #"{"until":{"_0":1}}"#], "a row in neither form is left for the read path")
        await #expect(throws: (any Error).self) { _ = try await reader.get(id: corrupt.id) }
        // The hop has run and the estate is at 1.17, so rerunning upgrade
        // cannot convert the row: it stays refused, and the fix-it names the
        // grant for the owner to re-issue.
        let refusal = await #expect(throws: GrantError.unconvertedWireForm(id: stuck.id, column: "scope_json")) {
            _ = try await reader.get(id: stuck.id)
        }
        #expect(refusal?.errorDescription == GrantWireForm.unconvertedFixIt(id: stuck.id, column: "scope_json"))
        let again = try await GrantWireFormMigration.run(storage: reopened, now: now.addingTimeInterval(1))
        #expect(again.converted == 0 && again.unreadableIDs.isEmpty, "a 1.17 stamp is a no-op")
        await reopened.close()
    }

    @Test("any other stamp is refused without change")
    func refusesOtherStamps() async throws {
        let (directory, url) = try temporaryURL()
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try sqlite(url)
        let store = try await GrantStore(storage: storage)
        try await EstateFormatStore(storage: storage).stamp(.v1_15, now: now)
        let g = Self.grant(scope: .wholeEstate, lifetime: .permanent, issuedAt: now)
        try await store.insert(g)
        try await Self.setColumns(storage, g.id, scope: #"{"wholeEstate":{}}"#, lifetime: #"{"permanent":{}}"#)
        await #expect(throws: GrantWireFormMigration.Error.unsupportedFormat(.v1_15)) {
            try await GrantWireFormMigration.run(storage: storage, now: now)
        }
        let columns = try await Self.columns(storage, g.id)
        #expect(columns == [#"{"wholeEstate":{}}"#, #"{"permanent":{}}"#])
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_15)
        await storage.close()
    }
}
