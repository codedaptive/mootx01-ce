// MootProductIdentity+LoggingTests.swift — the Logging category rule.

import Foundation
import Testing
@testable import MootProductIdentity

extension MootProductIdentityTests {
    @Test func loggingCategoryIsModuleOrModuleDotTopic() {
        #expect(MootProductIdentity.Logging.category("CorpusKit") == "CorpusKit")
        #expect(MootProductIdentity.Logging.category("ConvergenceKitCloudKit", topic: "Engine") == "ConvergenceKitCloudKit.Engine")
        #expect(MootProductIdentity.Logging.category("LocusKit", topic: "") == "LocusKit")
        #expect(MootProductIdentity.Keychain.syncTierService("2") == "com.codedaptive.mootx01.sync-tier.2")
    }
}
