import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncProofOfPossession {
  static func agreementResponse(
    challengeBytes: Data,
    privateKey: P256.KeyAgreement.PrivateKey
  ) throws -> Data {
    let parsed = try parseChallenge(challengeBytes, role: .agreement)
    guard let verifierBytes = parsed.verifierPublicKey else {
      throw SecretSyncCustodyError.invalidProof
    }
    do {
      let verifier = try P256.KeyAgreement.PublicKey(
        x963Representation: verifierBytes
      )
      return response(
        sharedSecret: try privateKey.sharedSecretFromKeyAgreement(
          with: verifier
        ),
        challengeBytes: challengeBytes
      )
    } catch let error as SecretSyncCustodyError {
      throw error
    } catch {
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  static func agreementResponse(
    challengeBytes: Data,
    privateKey: SecureEnclave.P256.KeyAgreement.PrivateKey
  ) throws -> Data {
    let parsed = try parseChallenge(challengeBytes, role: .agreement)
    guard let verifierBytes = parsed.verifierPublicKey else {
      throw SecretSyncCustodyError.invalidProof
    }
    do {
      let verifier = try P256.KeyAgreement.PublicKey(
        x963Representation: verifierBytes
      )
      return response(
        sharedSecret: try privateKey.sharedSecretFromKeyAgreement(
          with: verifier
        ),
        challengeBytes: challengeBytes
      )
    } catch let error as SecretSyncCustodyError {
      throw error
    } catch {
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  static func response(
    sharedSecret: SharedSecret,
    challengeBytes: Data
  ) -> Data {
    let key = sharedSecret.hkdfDerivedSymmetricKey(
      using: SHA256.self,
      salt: Data(),
      sharedInfo: challengeBytes,
      outputByteCount: 32
    )
    return Data(
      HMAC<SHA256>.authenticationCode(
        for: challengeBytes,
        using: key
      )
    )
  }

  static func constantTimeEqual(_ lhs: Data, _ rhs: Data) -> Bool {
    guard lhs.count == rhs.count else { return false }
    var difference: UInt8 = 0
    for (left, right) in zip(lhs, rhs) {
      difference |= left ^ right
    }
    return difference == 0
  }
}
