import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

func fixtureTranscript(
  generation: SecretSyncTestOnlyCustodyProvider.Generation,
  issuedAt: Date = Date(timeIntervalSince1970: 100),
  expiresAt: Date = Date(timeIntervalSince1970: 200)
) throws -> SecretSyncProofOfPossessionTranscript {
  try SecretSyncProofOfPossessionTranscript(
    challengeID: fixtureUUID(20),
    sessionID: fixtureUUID(21),
    issuedAt: issuedAt,
    expiresAt: expiresAt,
    deviceID: generation.deviceID,
    credentialID: generation.credentialID,
    signingPublicKey: generation.signingPublicKey,
    agreementPublicKey: generation.agreementPublicKey,
    authorityCredentialID: DeviceCredentialID(fixtureUUID(22)),
    freshnessCommitment: try SecretBootstrapFreshnessCommitment(
      scopeID: SecretScopeID(fixtureUUID(23)),
      latestPolicyEpoch: 7,
      headCommitDigest: fixtureDigest(0x71),
      policyDigest: fixtureDigest(0x72)
    )
  )
}
