import Foundation
import Testing
import PersistenceKit
import SynapseKit
@testable import CorpusKit

@Suite("SharedStoreOpenError")
struct SharedStoreOpenErrorTests {

    @Test(arguments: [
        (
            SynapseKitError.schemaStoreFailed(
                .frozenSchemaRequiresMigration(kitID: "SynapseKit", storedVersion: 1, declaredVersion: 2)),
            CorpusKitError.storeUnavailable("frozen schema requires migration: SynapseKit; run mootx01 upgrade")
        ),
        (
            SynapseKitError.storeConfigurationMismatch("sidecar differs"),
            CorpusKitError.invalidConfiguration("sidecar differs")
        ),
    ])
    func sharedStoreOpenErrorMapsEachLookupFailure(input: SynapseKitError, expected: CorpusKitError) throws {
        let mapped = try #require(sharedStoreOpenError(input) as? CorpusKitError)
        #expect(mapped == expected)
    }
}
