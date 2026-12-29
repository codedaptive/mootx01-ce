import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Eligibility, root injection, hygiene, self-report identity

@Suite("Ineligible shells perform zero side effects (Perkins P1)")
struct IneligibleZeroSideEffectTests {

    private static func ineligibleIdentities() -> [(SignedProcessIdentity, IneligibilityReason)] {
        [
            (SignedProcessIdentity(signingClass: .unsigned, teamIdentifier: nil,
                                   applicationGroups: [], keychainAccessGroups: [], bundleIdentifier: nil),
             .unsigned),
            (SignedProcessIdentity(signingClass: .adHoc, teamIdentifier: nil,
                                   applicationGroups: [ProviderEligibilityJudge.requiredAppGroup],
                                   keychainAccessGroups: [], bundleIdentifier: "x"),
             .adHocSigned),
            (SignedProcessIdentity(signingClass: .developerID, teamIdentifier: testTeam,
                                   applicationGroups: [ProviderEligibilityJudge.requiredAppGroup],
                                   keychainAccessGroups: ["WRONG00000." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
                                   bundleIdentifier: "x"),
             .wrongTeam),
            (SignedProcessIdentity(signingClass: .developerID, teamIdentifier: testTeam,
                                   applicationGroups: [],
                                   keychainAccessGroups: [testTeam + "." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
                                   bundleIdentifier: "x"),
             .wrongGroup),
        ]
    }

    @Test("each ineligible class exits before the lock with zero callbacks")
    func fourClassesZeroSideEffects() async throws {
        for (identity, reason) in Self.ineligibleIdentities() {
            let harness = ProviderHarness(identity: identity)
            await #expect(throws: DaemonProviderError.ineligible(reason)) {
                _ = try await harness.provider.activate()
            }
            // Zero Keychain, estate, bind, or session callbacks — and no lock
            // file was ever created in the scratch container.
            #expect(harness.sideEffectCallbackCount == 0)
            let providerDir = harness.scratch.url
                .appendingPathComponent("Library/Application Support/MOOTx01/provider")
            #expect(!FileManager.default.fileExists(atPath: providerDir.appendingPathComponent("provider.lock").path))
        }
    }
}
