import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import NeuronKit

@Suite("Estate maintenance I-3 scan")
struct EstateMaintenanceForbiddenScanTests {
    @Test("Admitted captures scan clean and secret public capture is refused")
    func forbiddenScanOfRealCaptures() async throws {
        try await withWarmSharedEstateLock {
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "maintenance-forbidden-test")
            let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
            let storage = InMemoryStorage(configuration: config)
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
            let handle = try await kit.open(storage: storage, owner: owner, now: now)
            for (content, sensitivity, exportability) in [
                ("secret private", AdjectiveSensitivity.secret, AdjectiveExportability.private_),
                ("normal public", .normal, .public_),
            ] {
                let frame = CaptureFrame(content: content, channel: .typed, room: "maintenance",
                    latticeAnchor: .udc("000"), addedBy: "integration", embeddingModelID: "test",
                    sensitivity: sensitivity, exportability: exportability)
                _ = try await kit.capture(handle, frame, now: now)
            }
            let forbidden = CaptureFrame(content: "secret public", channel: .typed, room: "maintenance",
                latticeAnchor: .udc("000"), addedBy: "integration", embeddingModelID: "test",
                sensitivity: .secret, exportability: .public_)
            do {
                _ = try await kit.capture(handle, forbidden, now: now)
                Issue.record("Expected I-22 capture refusal")
            } catch let VerbError.underlyingEstateFailure(verb, reason) {
                #expect(verb == "capture")
                #expect(reason.contains("I-22: secret row cannot be exportable"))
            } catch {
                Issue.record("Unexpected capture error: \(error)")
            }
            let rows = try await EstateMaintenanceReader(handle: handle, kit: kit).allActiveDrawers()
            #expect(rows.count == 2)
            #expect(rows.filter { MaintenanceDaemon.isForbiddenCombination($0) }.isEmpty)
        }
    }
}
