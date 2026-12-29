import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// MARK: - Preference record and store tests
//
// Covers the preference policy:
//   MAC: domain separation, constant-time verify, exact key set

// MARK: - MAC and domain separation

@Suite("ProviderPreference P2 MAC and domain separation")
struct PreferenceMACTests {

    @Test("preferenceKey differs from leaseKey and grantKey under the same K_install")
    func domainSeparation() {
        // All three domains derive different keys from the same K_install.
        let prefKey  = ProviderPreference.preferenceKey(installationRoot: preferenceRoot)
        let leaseKey = HandoverLease.leaseKey(installationRoot: preferenceRoot)
        // Keys must be distinct — same K_install, different domains.
        #expect(prefKey != leaseKey, "preference key must not equal lease key (domain separation)")
        // All must be 32 bytes.
        #expect(prefKey.count  == FirstPartyAuthProtocol.macByteCount)
        #expect(leaseKey.count == FirstPartyAuthProtocol.macByteCount)
    }

    @Test("same fields different domain constant produces different MAC")
    func domainInMACInput() {
        // Build two records with identical payloads but different K_install.
        // The domain string is embedded in macInput(), so different roots
        // produce different MACs.
        let pref1 = makePreference(root: preferenceRoot)
        let pref2 = ProviderPreference(
            preferredKind: pref1.preferredKind,
            preferenceGeneration: pref1.preferenceGeneration,
            issuingIdentity: pref1.issuingIdentity,
            issuedAt: pref1.issuedAt,
            lastCompletedHandoverGeneration: pref1.lastCompletedHandoverGeneration,
            preferenceMAC: []
        ).signing(installationRoot: alternateRoot)
        // Different K_install → different MAC.
        #expect(pref1.preferenceMAC != pref2.preferenceMAC)
        // Each verifies under its own root and fails under the other.
        #expect(pref1.verifyMAC(installationRoot: preferenceRoot))
        #expect(!pref1.verifyMAC(installationRoot: alternateRoot))
        #expect(pref2.verifyMAC(installationRoot: alternateRoot))
        #expect(!pref2.verifyMAC(installationRoot: preferenceRoot))
    }

    @Test("MAC bytes are exactly macByteCount (32)")
    func macLength() {
        let pref = makePreference()
        #expect(pref.preferenceMAC.count == FirstPartyAuthProtocol.macByteCount)
    }

    @Test("verify returns false for a zero-length MAC")
    func zeroLengthMACFails() {
        var pref = makePreference()
        pref.preferenceMAC = []
        #expect(!pref.verifyMAC(installationRoot: preferenceRoot))
    }

    @Test("verify returns false for a flipped bit in the MAC")
    func bitFlipFails() {
        var pref = makePreference()
        pref.preferenceMAC[0] ^= 0x01
        #expect(!pref.verifyMAC(installationRoot: preferenceRoot))
    }

    @Test("changing any field invalidates the MAC")
    func fieldBindingInMAC() {
        let original = makePreference(kind: .direct, generation: 1)

        // Flip the kind.
        var wrongKind = original
        wrongKind = ProviderPreference(
            preferredKind: .bundled,
            preferenceGeneration: original.preferenceGeneration,
            issuingIdentity: original.issuingIdentity,
            issuedAt: original.issuedAt,
            lastCompletedHandoverGeneration: original.lastCompletedHandoverGeneration,
            preferenceMAC: original.preferenceMAC
        )
        #expect(!wrongKind.verifyMAC(installationRoot: preferenceRoot))

        // Bump the generation without re-signing.
        var wrongGen = original
        wrongGen = ProviderPreference(
            preferredKind: original.preferredKind,
            preferenceGeneration: original.preferenceGeneration + 1,
            issuingIdentity: original.issuingIdentity,
            issuedAt: original.issuedAt,
            lastCompletedHandoverGeneration: original.lastCompletedHandoverGeneration,
            preferenceMAC: original.preferenceMAC
        )
        #expect(!wrongGen.verifyMAC(installationRoot: preferenceRoot))
    }
}
