import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Eligibility, root injection, hygiene, self-report identity

@Suite("Eligibility judgment (Perkins P1)")
struct EligibilityJudgeTests {

    @Test("an eligible identity is judged eligible with the expanded group matched")
    func eligiblePasses() throws {
        let eligibility = try ProviderEligibilityJudge.judge(eligibleIdentity())
        #expect(eligibility.appGroupIdentifier == ProviderEligibilityJudge.requiredAppGroup)
        #expect(eligibility.expandedKeychainGroup == testTeam + "." + ProviderEligibilityJudge.requiredKeychainGroupSuffix)
        #expect(eligibility.signingIdentity.teamIdentifier == testTeam)
        #expect(eligibility.signingIdentity.signingClass == .developerID)
    }

    @Test("the MACD-2a team-prefixed runtime App Group spelling is accepted and propagated")
    func teamPrefixedAppGroupAccepted() throws {
        let runtime = testTeam + "." + ProviderEligibilityJudge.requiredAppGroup
        let identity = SignedProcessIdentity(
            signingClass: .developerID, teamIdentifier: testTeam,
            applicationGroups: [runtime],
            keychainAccessGroups: [testTeam + "." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
            bundleIdentifier: "com.codedaptive.mootx01.test-shell"
        )
        let eligibility = try ProviderEligibilityJudge.judge(identity)
        // The resolver must be handed the SIGNED spelling, verbatim.
        #expect(eligibility.appGroupIdentifier == runtime)
    }

    @Test("all three signed channels are eligible")
    func signedChannelsEligible() throws {
        for signingClass in [SignedProcessIdentity.SigningClass.developerID, .appleDevelopment, .appleDistribution] {
            let eligibility = try ProviderEligibilityJudge.judge(eligibleIdentity(signingClass: signingClass))
            #expect(eligibility.identity.signingClass == signingClass)
        }
    }

    @Test("an unsigned shell is refused as unsigned")
    func unsignedRefused() {
        let identity = SignedProcessIdentity(
            signingClass: .unsigned, teamIdentifier: nil,
            applicationGroups: [], keychainAccessGroups: [], bundleIdentifier: nil
        )
        #expect(throws: DaemonProviderError.ineligible(.unsigned)) {
            try ProviderEligibilityJudge.judge(identity)
        }
    }

    @Test("an ad-hoc shell is refused as ad-hoc even when it claims the groups")
    func adHocRefused() {
        // Ad-hoc signatures can CLAIM any entitlement; nothing enforces them.
        let identity = SignedProcessIdentity(
            signingClass: .adHoc, teamIdentifier: nil,
            applicationGroups: [ProviderEligibilityJudge.requiredAppGroup],
            keychainAccessGroups: ["FAKETEAM00." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
            bundleIdentifier: "com.evil.adhoc"
        )
        #expect(throws: DaemonProviderError.ineligible(.adHocSigned)) {
            try ProviderEligibilityJudge.judge(identity)
        }
    }

    @Test("a keychain group with a foreign team prefix is refused as wrong-team")
    func wrongTeamRefused() {
        let identity = SignedProcessIdentity(
            signingClass: .developerID, teamIdentifier: testTeam,
            applicationGroups: [ProviderEligibilityJudge.requiredAppGroup],
            keychainAccessGroups: ["OTHERTEAM1." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
            bundleIdentifier: "com.codedaptive.mootx01.test-shell"
        )
        #expect(throws: DaemonProviderError.ineligible(.wrongTeam)) {
            try ProviderEligibilityJudge.judge(identity)
        }
    }

    @Test("a missing app group is refused as wrong-group")
    func missingAppGroupRefused() {
        let identity = SignedProcessIdentity(
            signingClass: .developerID, teamIdentifier: testTeam,
            applicationGroups: ["group.something.else"],
            keychainAccessGroups: [testTeam + "." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
            bundleIdentifier: "com.codedaptive.mootx01.test-shell"
        )
        #expect(throws: DaemonProviderError.ineligible(.wrongGroup)) {
            try ProviderEligibilityJudge.judge(identity)
        }
    }

    @Test("a missing team keychain group is refused as wrong-group")
    func missingKeychainGroupRefused() {
        let identity = SignedProcessIdentity(
            signingClass: .appleDistribution, teamIdentifier: testTeam,
            applicationGroups: [ProviderEligibilityJudge.requiredAppGroup],
            keychainAccessGroups: [testTeam + ".some.other.group"],
            bundleIdentifier: "com.codedaptive.mootx01.test-shell"
        )
        #expect(throws: DaemonProviderError.ineligible(.wrongGroup)) {
            try ProviderEligibilityJudge.judge(identity)
        }
    }
}
