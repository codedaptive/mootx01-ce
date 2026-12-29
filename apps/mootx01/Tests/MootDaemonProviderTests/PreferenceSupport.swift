import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Preference record and store tests
//
// Covers the preference policy:
//   exact five-field record shape
//   MAC: domain separation, constant-time verify, exact key set
//   ProviderPreferenceStore: atomic replace, fail-closed reads,
//          monotonic generation enforcement on write AND rollback detection
//          on read
//   ProviderPreferenceObservation summary (never raw bytes)
//   two legitimate writers; conflict detection = monotonic + MAC +
//          atomic replace

// MARK: Shared test data

let preferenceRoot = [UInt8](repeating: 0xAB, count: 32)
let alternateRoot  = [UInt8](repeating: 0xCD, count: 32)  // domain separation

let issuingIdentity = SigningIdentityDescriptor(
    teamIdentifier: testTeam,
    bundleIdentifier: "com.codedaptive.mootx01.app",
    signingClass: .appleDistribution
)

/// A baseline valid preference record (generation 1), signed under `preferenceRoot`.
func makePreference(
    kind: ProviderKind = .direct,
    generation: UInt64 = 1,
    issuedAt: UInt64 = 1_700_000_000,
    lastHandover: UInt64 = 0,
    root: [UInt8] = preferenceRoot
) -> ProviderPreference {
    ProviderPreference(
        preferredKind: kind,
        preferenceGeneration: generation,
        issuingIdentity: issuingIdentity,
        issuedAt: issuedAt,
        lastCompletedHandoverGeneration: lastHandover,
        preferenceMAC: []
    ).signing(installationRoot: root)
}

/// A per-test scratch directory and store.
struct PreferenceScratch {
    let scratch: ScratchDirectory
    let fileURL: URL
    let store: ProviderPreferenceStore

    init(root: [UInt8] = preferenceRoot) {
        scratch = ScratchDirectory()
        fileURL = scratch.url.appendingPathComponent("provider-preference.v1.json")
        store = ProviderPreferenceStore(fileURL: fileURL, installationRoot: root)
    }
}
