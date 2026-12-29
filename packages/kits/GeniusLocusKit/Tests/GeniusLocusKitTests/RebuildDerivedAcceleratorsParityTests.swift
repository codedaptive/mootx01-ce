import Testing
import Foundation
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
@testable import SynapseKit

/// Parity tests for `GeniusLocusKit.rebuildDerivedAccelerators(for:now:frozen:)`
/// (contract ruling S-79).
///
/// The rebuild writes the estate's derived tiers, so it applies the same
/// admission rules as the verb surface:
///
/// - A stale handle (not in the registry) raises `estateNotOpen`.
/// - A draining or quiesced estate raises `estateQuiesced` at entry. The rebuild
///   throws before it installs the tier it computed.
/// - A registered, mounted estate with no retained storage (a bare in-memory
///   estate) still gets a matrix tier. The tier's decay clock is the epoch-ms of
///   the caller's `now`, so two rebuilds at the same `now` install equal tiers.
/// - When the refresh ends, an estate that was drained or quiesced while it ran
///   raises `estateQuiesced`. An estate that was closed, or whose matrix worker
///   was replaced while it ran, raises `estateNotOpen`.
/// - A frozen rebuild, from the argument or from an estate opened frozen,
///   installs its tier and publishes no generation.
/// - The vector sidecar is flushed after a rebuild unless it is frozen, for a
///   storage-backed estate and for a bare one. A frozen rebuild leaves the sidecar
///   unwritten; an unfrozen rebuild writes a dirty one.
/// - A storage-backed rebuild that joins a refresh already running at another `now`
///   installs a tier stamped with its own `now`, with decayed C and T recomputed at
///   that clock.
///
/// The mid-refresh cases hold the refresh at its first audit-log read through
/// `ParkingStorage`, so the state change lands while the refresh is in flight.
/// No test sleeps: each one waits until the refresh reaches the park point.
///
/// Suite tag: S-79
@Suite("Rebuild derived accelerators — S-79 parity")
struct RebuildDerivedAcceleratorsParityTests {
    // MARK: - Fixtures

    /// Fixed clock. Never `Date()`: the tier's decay clock must be a function of this value.
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    /// `now` written out in epoch milliseconds. The expectation is a literal rather
    /// than a call to `EpochMillis.from`, so the test does not reuse the conversion
    /// it is checking.
    static let nowMillis: Int64 = 1_790_000_000_000

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// Open a fresh single-estate kit and return the kit, its handle, and the
    /// storage behind it.
    func openKit() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "rebuild-parity")
        let storage = makeStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.now)
        return (kit, handle, storage)
    }

    private func captureFrame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "rebuild-parity",
            latticeAnchor: .udc("000"),
            addedBy: "rebuild-parity",
            embeddingModelID: "test-model-v1"
        )
    }

    /// Files two drawers, so the audit log holds events and the tier has rows to count.
    func fileTwoDrawers(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        _ = try await kit.capture(handle, captureFrame("rebuild parity row one"), now: Self.now)
        _ = try await kit.capture(handle, captureFrame("rebuild parity row two"), now: Self.now.addingTimeInterval(1))
    }

    /// Shared check for the frozen paths: the rebuild installs a tier that reflects
    /// the two filed drawers, decayed as of `now`, and the matrix store has no
    /// active generation for the estate.
    func expectInstalledTierAndNoGeneration(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, _ storage: any Storage
    ) async throws {
        let installed = await kit.matrixTiers[handle]
        let tier = try #require(installed, "a frozen rebuild must still install its tier")
        #expect(tier.decayedAsOfMs == Self.nowMillis, "decay clock must be the epoch-ms of now")
        #expect(tier.liveRowCount == 2, "tier must reflect the two filed drawers")
        let generation = try await MatrixRecordStore(storage: storage).activeGeneration(estateID: handle.estateUUID)
        #expect(generation == nil, "a frozen rebuild must not publish a generation")
    }

    /// A `VectorStore` with a sidecar, holding one write that has not been flushed.
    ///
    /// The vector backing is a fresh in-memory storage, not the estate's. `shared`
    /// refuses a second sidecar for a storage that already has a live store, and the
    /// estate's storage already has one (the corpus's). A clean store flushes as a
    /// no-op, so the write is what gives the rebuild's flush something to write.
    /// The caller removes the returned sidecar file.
    func dirtySidecarStore() async throws -> (store: VectorStore, sidecar: URL) {
        let backing = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await backing.open(schema: VectorStore.schemaDeclaration)
        let sidecar = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-k608-\(UUID().uuidString).vec")
        let store = try VectorStore.shared(for: backing, sidecarURL: sidecar)
        try await store.addVectors(
            [(itemID: "rebuild-parity-item", engram: Engram(blocks: 0b1011, 0, 0, 0))],
            modelID: "rebuild-parity-model", modelVersion: "1", filedAt: Self.now)
        return (store, sidecar)
    }
}

// MARK: - Parked refresh

/// What `openParkedEstate` hands a mid-refresh test.
struct ParkedEstate {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let gate: RefreshGate
    /// The storage behind the estate, without the gate, for probes and replacement workers.
    let storage: InMemoryStorage
}
