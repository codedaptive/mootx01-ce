// EstateAdminTests.swift
//
// Engine integration tests: the admin-plane engine provisions estates of each
// kind/backend through GLK, reflects mount state, and drives the lifecycle verbs
// (quiesce/drain). All against SCRATCH estates (InMemory, or SQLite under a temp
// dir) — no real data is touched. The refusals that never reach GLK are in the
// unit target's EstateAdminTests.swift.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// A fixed creation instant keeps provisioning deterministic.
private let provisionNow = Date(timeIntervalSince1970: 1_765_000_000)

// MARK: - Provisioning

@Suite("EstateAdmin — provisioning")
struct EstateAdminProvisionTests {

    // Successful provisioning emits GLK telemetry, so these tests hold
    // intellectusTestMutex shared. They may run together, but never alongside
    // the exclusive end-to-end test that installs a sink and enables the gate.

    @Test("provision(.glk, InMemory) returns ok + a mounted estate")
    func provisionGLKInMemory() async throws {
        try await withSharedIntellectusLock {
            let admin = makeScratchAdmin()
            let result = try await admin.provision(adminRequest(kind: "GLK", backend: "InMemory"), now: provisionNow)
            #expect(result.ok)
            #expect(result.estateUUID != nil)
            #expect(result.mountState == "mounted")
        }
    }

    @Test("provision wire estateUUID is uppercase hyphenated and its hosted key is exact")
    func provisionWireEstateUUIDIsUppercaseHyphenated() async throws {
        try await withSharedIntellectusLock { () async throws -> Void in
            let admin = makeScratchAdmin()
            let result = try await admin.provision(adminRequest(name: "WireUUID", kind: "LocusOnly"), now: provisionNow)
            let uuid = try #require(result.estateUUID)
            let payload = await admin.payload()
            let data = try JSONEncoder().encode(payload)
            let wire = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
            let rows = try #require(wire["hosted"] as? [[String: Any]])
            let row = try #require(rows.first)
            let wireUUID = try #require(row["estateUUID"] as? String)
            #expect(wireUUID == uuid)
            #expect(wireUUID.utf8.count == 36 as Int)
            #expect(wireUUID.split(separator: "-", omittingEmptySubsequences: false).map(\.count) == [8, 4, 4, 4, 12] as [Int])
            #expect(wireUUID.utf8.filter { $0 != 45 }.allSatisfy { (byte: UInt8) -> Bool in
                (48...57).contains(byte) || (65...70).contains(byte) || (97...102).contains(byte)
            })
            // Provision generates a random UUID; require a hex letter so case cannot pass vacuously.
            try #require(wireUUID.uppercased().utf8.contains { (byte: UInt8) -> Bool in (65...70).contains(byte) })
            #expect(wireUUID == wireUUID.uppercased())
            let quiesced = try await admin.quiesce(EstateLifecycleRequest(estateUUID: uuid))
            #expect(quiesced.ok)
            let lowercase = uuid.lowercased()
            await #expect(throws: AdminError.unknownEstate(uuid: lowercase)) { () async throws -> Void in
                _ = try await admin.quiesce(EstateLifecycleRequest(estateUUID: lowercase))
            }
        }
    }

    @Test("provision(.corpusOnly) and (.locusOnly) both succeed")
    func provisionOtherKinds() async throws {
        try await withSharedIntellectusLock {
            let admin = makeScratchAdmin()
            let corpus = try await admin.provision(adminRequest(name: "C", kind: "CorpusOnly"), now: provisionNow)
            let locus = try await admin.provision(adminRequest(name: "L", kind: "LocusOnly"), now: provisionNow)
            #expect(corpus.ok)
            #expect(locus.ok)
        }
    }

    @Test("provision(.locusOnly, SQLite) writes the estate file under the scratch dir")
    func provisionSQLite() async throws {
        try await withSharedIntellectusLock {
            let dir = adminScratchEstatesDir()
            let admin = makeTestAdmin(
                estatesDirectory: dir,
                postureSource: .encrypted,
                keychainService: testEstateKeyService(for: dir))
            // LocusOnly wires no Corpus/VectorStore sub-stores, so it exercises the
            // SQLite-backed provisioning path cleanly. Nothing in this file runs the
            // .glk kind on SQLite.
            let result = try await admin.provision(adminRequest(name: "Durable", kind: "LocusOnly", backend: "SQLite"), now: provisionNow)
            #expect(result.ok)
            // The admin engine creates the estates dir and one .sqlite file in it.
            let files = (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []
            #expect(files.contains { $0.hasSuffix(".sqlite") })
        }
    }
}

// MARK: - Read reflection

@Suite("EstateAdmin — read reflection")
struct EstateAdminReflectionTests {

    @Test("payload reflects provisioned estates with kind/backend/mount-state")
    func payloadReflectsHosted() async throws {
        let admin = makeScratchAdmin()
        let uuid = try await hostTestRow(admin, name: "Reflected", kind: .glk, backend: .inMemory)
        let payload = await admin.payload()
        #expect(payload.hosted.count == 1)
        let entry = try #require(payload.hosted.first)
        #expect(entry.estateUUID == uuid)
        #expect(entry.estateName == "Reflected")
        #expect(entry.kind == "GLK")
        #expect(entry.backend == "InMemory")
        #expect(entry.mountState == "mounted")
    }
}

// MARK: - Lifecycle

@Suite("EstateAdmin — lifecycle")
struct EstateAdminLifecycleTests {

    @Test("quiesce transitions a mounted estate to quiesced")
    func quiesceTransitions() async throws {
        try await withSharedIntellectusLock {
            let admin = makeScratchAdmin()
            let r = try await admin.provision(adminRequest(kind: "LocusOnly"), now: provisionNow)
            let uuid = try #require(r.estateUUID)
            let q = try await admin.quiesce(EstateLifecycleRequest(estateUUID: uuid))
            #expect(q.ok)
            #expect(q.mountState == "quiesced")
            // Reflected in the read payload too.
            let payload = await admin.payload()
            #expect(payload.hosted.first?.mountState == "quiesced")
        }
    }

    @Test("drain transitions a mounted estate to quiesced")
    func drainTransitions() async throws {
        try await withSharedIntellectusLock {
            let admin = makeScratchAdmin()
            let r = try await admin.provision(adminRequest(kind: "LocusOnly"), now: provisionNow)
            let uuid = try #require(r.estateUUID)
            let d = try await admin.drain(EstateLifecycleRequest(estateUUID: uuid))
            #expect(d.ok)
            #expect(d.mountState == "quiesced")
        }
    }
}
