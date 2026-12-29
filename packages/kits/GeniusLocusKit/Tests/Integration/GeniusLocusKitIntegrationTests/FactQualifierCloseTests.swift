import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("Fact qualifier lifecycle")
struct FactQualifierCloseTests {
    @Test("close and reopen do not inherit qualifier, policy, or language")
    func closeDropsFactQualifier() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "qualifier-close")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        let keys = InMemoryEstateIdentityKeyStore()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: factOffNow)
        try await kit.activateFactQualifier(P14NegativeQualifier(), policy: .init(mode: .filter,
            profileID: "p14-qualified-en-v1", qualifiedForFiltering: true, languages: ["en"],
            positiveThreshold: 0.8, negativeThreshold: 0.2), languageHint: "en", for: handle)
        try #require(await kit.factQualifiers[handle] != nil)
        try #require(await kit.factQualificationPolicies[handle] != nil)
        try #require(await kit.factQualificationLanguages[handle] == "en")
        try await kit.close(handle)
        let reopened = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: factOffNow)
        try #require(reopened == handle)
        #expect(await kit.factQualifiers[reopened] == nil)
        #expect(await kit.factQualificationPolicies[reopened] == nil)
        #expect(await kit.factQualificationLanguages[reopened] == nil)
        try await kit.close(reopened)
    }
}
