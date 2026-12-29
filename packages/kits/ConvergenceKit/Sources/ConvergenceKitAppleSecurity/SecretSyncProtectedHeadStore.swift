import ConvergenceKit
import Foundation
import MootProductIdentity

/// Device-local rollback floor for validated SecretSync head commitments.
///
/// This store deliberately does not conform to
/// `ExternalBootstrapFreshnessAnchor`: local state cannot establish external
/// freshness or substitute for an enrolled peer/recovery checkpoint.
public actor SecretSyncProtectedHeadStore {
  static let baseService =
    MootProductIdentity.Keychain.secretSyncProtectedHeadService
  static let maximumRecordByteCount = 4_096
  private let keychain: any SecretSyncKeychainOperating

  /// Creates the production Data Protection Keychain-backed local floor.
  public init() {
    keychain = SecretSyncSystemKeychain()
  }

  init(keychain: any SecretSyncKeychainOperating) {
    self.keychain = keychain
  }

  /// Initializes a floor that does not exist yet, after external validation.
  ///
  /// Reads never call this method implicitly. Duplicate initialization fails
  /// closed so a caller cannot overwrite a protected floor accidentally.
  public func initialize(
    _ commitment: SecretBootstrapFreshnessCommitment
  ) async throws {
    do {
      _ = try await protectedHead(for: commitment.scopeID)
      throw SecretSyncCustodyError.rollbackDetected
    } catch SecretSyncCustodyError.missingProtectedHead {
      // Expected: initialization is the only path that creates the first floor record.
    }
    let bytes = try encode(commitment)
    switch await keychain.add(appendRequest(for: commitment, data: bytes)) {
    case .success:
      guard try await protectedHead(for: commitment.scopeID) == commitment else {
        throw SecretSyncCustodyError.rollbackDetected
      }
    case .duplicate:
      throw SecretSyncCustodyError.rollbackDetected
    case .missingEntitlement:
      throw SecretSyncCustodyError.missingEntitlement
    case .notFound, .failure:
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  /// Reads the protected floor without initializing or repairing it.
  public func protectedHead(
    for scopeID: SecretScopeID
  ) async throws -> SecretBootstrapFreshnessCommitment {
    let records: [Data]
    switch await keychain.readAll(historyRequest(for: scopeID)) {
    case .success(let result):
      guard !result.isEmpty else {
        throw SecretSyncCustodyError.corruptProtectedHead
      }
      records = result
    case .notFound:
      throw SecretSyncCustodyError.missingProtectedHead
    case .missingEntitlement:
      throw SecretSyncCustodyError.missingEntitlement
    case .failure:
      throw SecretSyncCustodyError.corruptProtectedHead
    }

    // Decode the complete immutable history before selecting a floor. Ignoring
    // one malformed or duplicated record could hide a same-epoch fork.
    let commitments = try records.map { try decode($0, scopeID: scopeID) }
    guard Set(commitments).count == commitments.count else {
      throw SecretSyncCustodyError.corruptProtectedHead
    }
    guard let maximumEpoch = commitments.map(\.latestPolicyEpoch).max() else {
      throw SecretSyncCustodyError.corruptProtectedHead
    }
    let highest = commitments.filter {
      $0.latestPolicyEpoch == maximumEpoch
    }
    guard highest.count == 1, let floor = highest.first else {
      throw SecretSyncCustodyError.rollbackDetected
    }
    return floor
  }

  /// Advances the floor only from its exact current value and predecessor.
  public func advance(
    _ request: SecretSyncProtectedHeadAdvance
  ) async throws {
    let current = try await protectedHead(for: request.expectedHead.scopeID)
    guard
      current == request.expectedHead,
      request.candidate.scopeID == current.scopeID,
      request.predecessorHeadDigest == current.headCommitDigest
    else {
      throw SecretSyncCustodyError.rollbackDetected
    }
    if request.candidate.latestPolicyEpoch == current.latestPolicyEpoch {
      guard request.candidate == current else {
        throw SecretSyncCustodyError.rollbackDetected
      }
      return
    }
    guard request.candidate.latestPolicyEpoch > current.latestPolicyEpoch else {
      throw SecretSyncCustodyError.rollbackDetected
    }
    let bytes = try encode(request.candidate)
    switch await keychain.add(
      appendRequest(for: request.candidate, data: bytes)
    ) {
    case .success:
      break
    case .duplicate:
      break
    case .missingEntitlement:
      throw SecretSyncCustodyError.missingEntitlement
    case .notFound, .failure:
      throw SecretSyncCustodyError.rollbackDetected
    }
    guard try await protectedHead(for: current.scopeID) == request.candidate else {
      throw SecretSyncCustodyError.rollbackDetected
    }
  }
}
