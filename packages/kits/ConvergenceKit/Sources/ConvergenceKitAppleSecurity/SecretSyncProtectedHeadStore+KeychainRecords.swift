import ConvergenceKit
import Foundation

extension SecretSyncProtectedHeadStore {
  func encode(
    _ commitment: SecretBootstrapFreshnessCommitment
  ) throws -> Data {
    do {
      let encoder = PropertyListEncoder()
      encoder.outputFormat = .binary
      let bytes = try encoder.encode(commitment)
      guard bytes.count <= Self.maximumRecordByteCount else {
        throw SecretSyncCustodyError.corruptProtectedHead
      }
      return bytes
    } catch let error as SecretSyncCustodyError {
      throw error
    } catch {
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  func decode(
    _ bytes: Data,
    scopeID: SecretScopeID
  ) throws -> SecretBootstrapFreshnessCommitment {
    guard !bytes.isEmpty, bytes.count <= Self.maximumRecordByteCount else {
      throw SecretSyncCustodyError.corruptProtectedHead
    }
    do {
      let commitment = try PropertyListDecoder().decode(
        SecretBootstrapFreshnessCommitment.self,
        from: bytes
      )
      guard commitment.scopeID == scopeID else {
        throw SecretSyncCustodyError.corruptProtectedHead
      }
      return commitment
    } catch let error as SecretSyncCustodyError {
      throw error
    } catch {
      throw SecretSyncCustodyError.corruptProtectedHead
    }
  }

  func appendRequest(
    for commitment: SecretBootstrapFreshnessCommitment,
    data: Data?
  ) -> SecretSyncKeychainRequest {
    SecretSyncKeychainRequest(
      service: service(for: commitment.scopeID),
      account: Self.account(for: commitment),
      data: data,
      accessibility: .whenUnlockedThisDeviceOnly,
      synchronizable: false,
      usesDataProtectionKeychain: true
    )
  }

  func historyRequest(
    for scopeID: SecretScopeID
  ) -> SecretSyncKeychainRequest {
    SecretSyncKeychainRequest(
      service: service(for: scopeID),
      account: nil,
      data: nil,
      accessibility: .whenUnlockedThisDeviceOnly,
      synchronizable: false,
      usesDataProtectionKeychain: true
    )
  }

  private func service(for scopeID: SecretScopeID) -> String {
    Self.baseService + "." + scopeID.rawValue.uuidString.lowercased()
  }

  private static func account(
    for commitment: SecretBootstrapFreshnessCommitment
  ) -> String {
    let epoch = String(
      format: "epoch-%020llu-",
      commitment.latestPolicyEpoch
    )
    let digest = commitment.headCommitDigest.bytes.map {
      String(format: "%02x", $0)
    }.joined()
    return epoch + digest
  }
}
