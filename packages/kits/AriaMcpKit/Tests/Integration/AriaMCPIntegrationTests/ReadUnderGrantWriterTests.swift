import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP
@testable import GeniusLocusKit

@Suite("Read under grant writer")
struct ReadUnderGrantWriterTests {
    private static let first = "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC"

    @Test func writeReadUnderGrantRefusesANonUUIDDrawerID() async throws {
        // (drawer id, refused as malformed, read-under-grant rows written)
        let rows: [(String, Bool, Int)] = [("not-a-uuid", true, 0), (Self.first, false, 1)]
        for (id, malformed, written) in rows {
            let kit = GeniusLocusKit()
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let owner = OwnerCredentials(ownerIdentifier: "read-gate-\(UUID())")
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
            let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
            let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
            let candidate = ReadUnderGrantCandidate(id: id, sensitivity: .restricted)
            if malformed {
                await #expect(throws: ReadUnderGrantWriter.MalformedDrawerID(drawerID: id), "\(id)") {
                    try await writer.write(candidate)
                }
            } else {
                try await writer.write(candidate)
            }
            let entries = try await kit.auditLog(for: handle).orderedEntries
            #expect(entries.filter { $0.verb == .sensitivityReadUnderGrant }.count == written, "\(id)")
            try await kit.close(handle)
        }
    }
}
