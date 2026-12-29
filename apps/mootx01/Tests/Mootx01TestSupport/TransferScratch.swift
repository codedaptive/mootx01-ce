import Foundation
import GeniusLocusKit
import LocusKit
import MootCommunityDaemon
import PersistenceKit
import PersistenceKitInMemory

/// Per-test scratch with an in-memory estate + real temp layout and dest directories.
public struct TransferScratch {
    public let layoutURL: URL
    public let destDirURL: URL
    public let kit: GeniusLocusKit
    public let handle: EstateHandle

    public init() async throws {
        let layout = FileManager.default.temporaryDirectory
            .appendingPathComponent("d1-layout-\(UUID().uuidString)", isDirectory: true)
        let dest = FileManager.default.temporaryDirectory
            .appendingPathComponent("d1-dest-\(UUID().uuidString)", isDirectory: true)
        layoutURL = layout
        destDirURL = dest
        do {
            try FileManager.default.createDirectory(
                at: layout, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
            try FileManager.default.createDirectory(
                at: dest, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
            kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "transfer-tests-\(UUID())")
            let storage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
            )
            _ = try await Estate.create(storage: storage, owner: owner, now: testNow)
            handle = try await kit.open(storage: storage, owner: owner, now: testNow)
        } catch {
            // A throwing init never returns a value, so the caller's defer cannot
            // run. Delete both directories here, on the throw path only.
            try? FileManager.default.removeItem(at: layout)
            try? FileManager.default.removeItem(at: dest)
            throw error
        }
    }

    public func remove() {
        try? FileManager.default.removeItem(at: layoutURL)
        try? FileManager.default.removeItem(at: destDirURL)
    }

    /// Construct a transfer coordinator backed by this estate.
    public func makeCoordinator() -> CommunityTransferCoordinator {
        CommunityTransferCoordinator(layoutURL: layoutURL, kit: kit, handle: handle)
    }

    /// Construct a CommunityContractDispatch wired with a transfer coordinator.
    public func makeDispatch(coordinator: CommunityTransferCoordinator? = nil) -> CommunityContractDispatch {
        let coord = coordinator ?? makeCoordinator()
        return CommunityContractDispatch(
            state: CommunityProviderState(
                instanceIdentifier: UUID(),
                estateIdentifier: UUID()
            ),
            lifecycle: nil,
            capture: nil,
            review: nil,
            obsidian: nil,
            transfer: coord
        )
    }
}
