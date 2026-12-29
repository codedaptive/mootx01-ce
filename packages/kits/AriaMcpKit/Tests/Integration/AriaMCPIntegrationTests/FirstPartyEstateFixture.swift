// FirstPartyEstateFixture.swift — a new in-memory estate served by a first-party provider.

import AriaMCPTestSupport
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import AriaMCP

/// A new estate, migrated and wired, holding `captures` drawers of one content,
/// served by a `FirstPartyProviderExecutor` at `posture` and called as a manager session.
struct FirstPartyEstateFixture {
    private enum SetupError: Error { case notNewEstate }

    let kit: GeniusLocusKit
    let storage: InMemoryStorage
    let handle: EstateHandle
    let provider: FirstPartyProviderExecutor
    let call: FirstPartyProviderCallContext
    let drawerIDs: [String]
    /// A minute before setup: the lower bound for reading the estate's recall traces.
    let since: Date

    static func open(owner: String, posture: EstatePosture, content: String, captures: Int = 1) async throws -> Self {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        guard case .new(let database) = try await EstateDatabaseClassifier.classify(storage: storage) else {
            throw SetupError.notNewEstate
        }
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: owner),
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let now = Date()
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: database, now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        let frame = CaptureFrame(content: content, channel: .typed, room: "Inbox",
            latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test", exportability: .public_, wing: "Memory")
        var drawerIDs: [String] = []
        for _ in 0..<captures { drawerIDs.append(try await kit.capture(handle, frame, mode: .impatient, now: now).id) }
        let provider = FirstPartyProviderExecutor(posture: posture)
        await provider.installFirstPartyProviderExecutorContext(ReviewerEstateContext(session: .init(kit: kit, handle: handle)))
        let identity = FirstPartyServerIdentity(name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(),
            estateIdentifier: handle.estateUUID, descriptorGeneration: 1, credentialGeneration: 1,
            contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        return Self(kit: kit, storage: storage, handle: handle, provider: provider,
            call: .managerSession(identity: identity), drawerIDs: drawerIDs, since: now.addingTimeInterval(-60))
    }
}
