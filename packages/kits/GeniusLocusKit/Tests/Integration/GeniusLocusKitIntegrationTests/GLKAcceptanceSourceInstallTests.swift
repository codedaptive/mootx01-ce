import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite(.scratchDirectory) struct GLKAcceptanceSourceInstallTests {
    private func provision() async throws -> (URL, UUID, OwnerCredentials) {
        let url = TestScratch.directory.appendingPathComponent("acceptance-\(UUID().uuidString).sqlite3")
        let estateID = UUID()
        let owner = OwnerCredentials(ownerIdentifier: "acceptance-source-test")
        let token = try newEstateDatabase(at: url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5)))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(newDatabase: token, storage: storage, owner: owner,
            params: EstateProvisionParams(estateName: "Acceptance", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral), now: testSupportEstateInstant)
        try await kit.close(handle)
        return (url, estateID, owner)
    }

    @Test(arguments: [false, true])
    func openInstallsAcceptanceSource(frozen: Bool) async throws {
        let (url, estateID, owner) = try await provision()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5)))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: frozen, now: testSupportEstateInstant)
        let estate = try await kit.estate(for: handle)
        #expect(await estate.hasFactDerivationAcceptanceSource == true)
        let source = GLKFactDerivationAcceptanceSource(storage: storage)
        #expect(try await source.carriesBindingProtocolByEstateFormat() == true)
        #expect(try await FactDerivationBindingStore.hasProtocolSchema(storage: storage) == true)
        try await kit.close(handle)
    }

    @Test func deriveInstallsAcceptanceSource() async throws {
        let (url, estateID, owner) = try await provision()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5)))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testSupportEstateInstant)
        let branchHandle = try await kit.glkDeriveBranch(name: "branch", from: handle,
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let branch = try #require(branchHandle as? EstateBranch)
        #expect(await branch.branchEstate.hasFactDerivationAcceptanceSource == true)
        try await kit.close(handle)
    }
}
