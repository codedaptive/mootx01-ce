import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

public protocol VaultBridgeEstateFixtures {}

extension VaultBridgeEstateFixtures {

    /// Open one estate through GeniusLocusKit over in-memory storage.
    public func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "vaultkit-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }

    public func makeTempVault() -> URL {
        FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-bridge-\(UUID().uuidString)", isDirectory: true)
    }

    public func write(_ text: String, to url: URL) throws {
        try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try text.write(to: url, atomically: true, encoding: .utf8)
    }

    /// Build a one-note fixture vault with a wikilink. Returns the vault URL.
    public func seedVault() throws -> URL {
        let vault = makeTempVault()
        // The caller's defer is registered only after this returns, so a throw
        // from the write below must remove the partly written vault here.
        var seeded = false
        defer { if !seeded { try? FileManager.default.removeItem(at: vault) } }
        try write(
            """
            ---
            room: research
            ---
            A study of [[Benzene]] and its ring structure.
            """,
            to: vault.appendingPathComponent("Chem/Aromatics.md")
        )
        seeded = true
        return vault
    }

    /// Unconfirmed capture-inbox drawers in an estate. Uses
    /// `filterChain: [.unconfirmed]`, so only the unconfirmed subset is returned.
    /// `now` is the recall instant: the caller's fixed instant, at or after its writes.
    public func currentDrawers(_ kit: GeniusLocusKit, _ handle: EstateHandle, now: Date) async throws -> [Drawer] {
        try await kit.recall(handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full), now: now)
    }

    /// Resolve display names (wing, room) for drawers from the node tree.
    /// Drawer does not store wing or room; this helper resolves them for assertions
    /// that need the display names.
    public func resolveNames(
        _ drawers: [Drawer], kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> [String: (wing: String, room: String)] {
        return try await kit.resolveNodeNames(handle, parentNodeIds: drawers.map(\.parentNodeId))
    }

    /// Resolve display names for a single drawer.
    public func resolveNames(
        _ drawer: Drawer, kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> (wing: String, room: String) {
        let names = try await resolveNames([drawer], kit: kit, handle: handle)
        return names[drawer.parentNodeId] ?? (wing: "", room: "")
    }
}
