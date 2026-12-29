import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

struct U6BFixture: Sendable {
  let requestID = UUID(uuidString: "10000000-0000-0000-0000-000000000001")!
  let scopeID = SecretScopeID(
    UUID(uuidString: "20000000-0000-0000-0000-000000000002")!
  )
  let currentGenerationID = SecretGenerationID(
    UUID(uuidString: "30000000-0000-0000-0000-000000000003")!
  )
  let replacementGenerationID = SecretGenerationID(
    UUID(uuidString: "40000000-0000-0000-0000-000000000004")!
  )
  let freshness: SecretBootstrapFreshnessCommitment

  init() {
    freshness = try! SecretBootstrapFreshnessCommitment(
      scopeID: scopeID,
      latestPolicyEpoch: 9,
      headCommitDigest: SecretRecordDigest(bytes: Data(repeating: 0x11, count: 32)),
      policyDigest: SecretRecordDigest(bytes: Data(repeating: 0x22, count: 32))
    )
  }

  func custody(
    offset: Int = 0,
    failOutput: Bool = false
  ) -> SecretSyncRecoveryKeyCustody {
    let inputs = U6BDeterministicInputs(offset: offset)
    let builder: SecretSyncRecoveryKeyCustody.EvidenceBuilder
    if failOutput {
      builder = { _, _, _, _, _ in
        throw SecretSyncRecoveryError.outputFailure
      }
    } else {
      builder = { operation, requestID, descriptor, commitment, signature in
        try SecretSyncRecoveryKeyCustody.defaultOperationEvidence(
          operation: operation,
          requestID: requestID,
          descriptor: descriptor,
          commitment: commitment,
          signature: signature
        )
      }
    }
    return SecretSyncRecoveryKeyCustody(
      entropySource: inputs.entropy,
      uuidSource: inputs.uuid,
      operationEvidenceBuilder: builder
    )
  }
}
