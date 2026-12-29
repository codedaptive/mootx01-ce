import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import NeuronKit

let dreamStateNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Real GLK estate; LocusKit is retained only to seed deterministic recall rows.
struct DreamStateEstate {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let locus: LocusKit.Estate

    static func open() async throws -> Self {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "dream-state-rit")
        let locus = try await LocusKit.Estate.create(storage: storage, owner: owner, now: dreamStateNow)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: dreamStateNow)
        return Self(kit: kit, handle: handle, locus: locus)
    }

    func seedUsedPair() async throws -> [String] {
        var ids: [String] = []
        for index in 0..<2 {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: "dream-state drawer \(index)", channel: .typed,
                room: "dream-state", latticeAnchor: .udc("000"),
                addedBy: "integration", embeddingModelID: "no-embedding"
            ), now: dreamStateNow)
            ids.append(drawer.id)
        }
        try await locus.insertRecallTraces(ids.enumerated().map { index, id in
            RecallTraceItem(id: "dream-state-trace-\(index)", target: id,
                            recalledAt: dreamStateNow, operationalBitmap: RecallTraceItem.flagUsed)
        }, now: dreamStateNow)
        let traces = try await kit.recentRecallTraces(in: handle, since: dreamStateNow, now: dreamStateNow)
        #expect(Set(traces.filter(\.used).map(\.target)) == Set(ids))
        return ids
    }

    var policyStore: EstateManifestDreamingPolicyStore {
        EstateManifestDreamingPolicyStore(handle: handle, kit: kit)
    }

    func close() async throws { try await kit.close(handle) }
}
