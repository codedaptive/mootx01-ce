import Foundation
import Testing
import AriaMCP
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport

/// Public-surface coverage for `FirstPartyInProcessProvider` (R-44).
///
/// This file has no `@testable` import, so Swift checks every name here against
/// access control as a consumer sees it. A consumer such as the Community daemon
/// or `mootx01 serve` reaches the entry only through these declarations.
@Suite("FirstPartyInProcessProvider public surface")
struct FirstPartyInProcessProviderPublicTests {

    @Test("discovery and compatibility are the stable catalog's current tuple")
    func discoveryAndCompatibilityMatchTheCatalog() {
        #expect(FirstPartyInProcessProvider.discovery == FirstPartyProviderCatalog.discovery)
        #expect(FirstPartyInProcessProvider.compatibility == .object([
            "contract_version": .string(FirstPartyProviderCatalog.contractVersion),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string(FirstPartyProviderCatalog.capabilityDigest),
        ]))
    }

    @Test("the public initializer serves one successful current-tuple call from an in-memory estate")
    func publicInitializerAnswersACurrentTupleCall() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "first-party-in-process-public-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let provider = await FirstPartyInProcessProvider(
            estateSession: FirstPartyProviderEstateSession(kit: kit, handle: handle))

        let result = try await provider.callTool(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("public in-process capture"),
                "subject": .string("public"),
                "location": .string("test"),
            ]),
            compatibility: FirstPartyInProcessProvider.compatibility)

        #expect(result.objectValue?["isError"] == .bool(false))
    }
}
