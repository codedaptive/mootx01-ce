// EstateProvisionIdempotentTests.swift
// T4: re-provisioning the same storage is refused as not new. Design notes are in
// EstateProvisionLifecycleTests.swift.

import Testing
import GeniusLocusKitTestSupport
import GeniusLocusKit

// MARK: - T4: Creation only (S-234 R-3) — re-provisioning same storage is refused

@Suite("EstateProvision — creation only", .scratchDirectory)
struct EstateProvisionIdempotentTests {

    @Test
    func reprovisioningSameStorageIsRefusedAsNotNew() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = glkParams()

        // First provision succeeds.
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: fixedReferenceTime
        )

        // Second provision on the same storage with the same token:
        // provisioning is creation only (S-234 R-3), and the storage is stamped now,
        // so step 0 refuses it as not new before any write. No fresh token
        // exists for it: classify answers `.stamped`.
        do {
            _ = try await kit.provision(
                newDatabase: newDatabase,
                storage: storage,
                owner: provisionTestOwner,
                params: params, now: fixedReferenceTime
            )
            Issue.record("Expected the R-3 refusal for re-provisioning same storage")
        } catch let error as GeniusLocusKitError {
            switch error {
            case .underlyingEstateFailure(let reason):
                #expect(reason.contains("source database is not new"),
                        "the refusal names the cause, got \(reason)")
            default:
                Issue.record("Expected underlyingEstateFailure (source database is not new) but got: \(error)")
            }
        }
    }

    @Test
    func provisioningDistinctStoragesSucceeds() async throws {
        let kit = GeniusLocusKit()
        let s1 = makeInMemoryStorage()
        let s2 = makeInMemoryStorage()

        let h1 = try await kit.provision(newDatabase: try await newEstateDatabase(s1), storage: s1, owner: provisionTestOwner, params: glkParams(estateName:"Estate1"), now: fixedReferenceTime)
        let h2 = try await kit.provision(newDatabase: try await newEstateDatabase(s2), storage: s2, owner: provisionTestOwner, params: glkParams(estateName:"Estate2"), now: fixedReferenceTime)

        // Two distinct estates — handles must be different.
        #expect(h1.estateUUID != h2.estateUUID)
        let count = await kit.openEstateCount
        #expect(count == 2)
    }
}
