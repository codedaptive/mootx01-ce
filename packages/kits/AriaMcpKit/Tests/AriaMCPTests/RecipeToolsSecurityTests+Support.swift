// RecipeToolsSecurityTests+Support.swift: the shared estate opener for the recipe tools security suite.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport

extension RecipeToolsSecurityTests {

    func openEstate(in kit: GeniusLocusKit) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "sec-test"), now: pinnedCaptureInstant)
        return try await kit.open(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "sec-test"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
    }
}
