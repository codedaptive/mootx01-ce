import Testing
import Foundation
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import GeniusLocusKit
@testable import SynapseKit

@Suite("Drain frozen vector sidecar")
struct DrainFrozenSidecarTests {
    private static let now = Date(timeIntervalSince1970: 1_790_000_000)

    private func openKit(in directory: URL, frozen: Bool) async throws -> (GeniusLocusKit, EstateHandle) {
        let owner = OwnerCredentials(ownerIdentifier: "drain-sidecar")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: directory.appendingPathComponent("estate.sqlite")),
            encryptionConfig: .plaintext))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                       identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: frozen, now: Self.now)
        return (kit, handle)
    }

    /// A separate backing avoids the estate's already-shared corpus store. Adding
    /// a vector makes the sidecar dirty so a flush cannot pass as a clean no-op.
    /// The caller removes the returned sidecar file.
    private func dirtySidecarStore() async throws -> (store: VectorStore, sidecar: URL) {
        let backing = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await backing.open(schema: VectorStore.schemaDeclaration)
        let sidecar = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-drain-sidecar-\(UUID().uuidString).vec")
        let store = try VectorStore.shared(for: backing, sidecarURL: sidecar)
        try await store.addVectors(
            [(itemID: "drain-sidecar-item", engram: Engram(blocks: 0b1011, 0, 0, 0))],
            modelID: "drain-sidecar-model", modelVersion: "1", filedAt: Self.now)
        return (store, sidecar)
    }

    @Test("Draining a frozen-open estate leaves its dirty vector sidecar unwritten")
    func frozenDrainLeavesVectorSidecarUnwritten() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-drain-frozen-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let (kit, handle) = try await openKit(in: directory, frozen: true)
        let (vectors, sidecar) = try await dirtySidecarStore()
        defer { try? FileManager.default.removeItem(at: sidecar) }
        await kit.registerVectorStore(vectors, for: handle)
        let writesBefore = await vectors.sidecarWriteCount

        try await kit.drain(handle)

        let writesAfter = await vectors.sidecarWriteCount
        #expect(writesAfter == writesBefore, "a frozen-open estate must not flush its vector sidecar during drain")
        let state = await kit.mountState(for: handle)
        #expect(state == .quiesced)
    }

    /// This control proves the frozen case uses a dirty store that drain would flush.
    @Test("Draining an unfrozen estate flushes its dirty vector sidecar")
    func unfrozenDrainFlushesVectorSidecar() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-drain-unfrozen-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let (kit, handle) = try await openKit(in: directory, frozen: false)
        let (vectors, sidecar) = try await dirtySidecarStore()
        defer { try? FileManager.default.removeItem(at: sidecar) }
        await kit.registerVectorStore(vectors, for: handle)
        let writesBefore = await vectors.sidecarWriteCount

        try await kit.drain(handle)

        let writesAfter = await vectors.sidecarWriteCount
        #expect(writesAfter > writesBefore, "an unfrozen estate must flush its dirty vector sidecar during drain")
        let state = await kit.mountState(for: handle)
        #expect(state == .quiesced)
    }
}
