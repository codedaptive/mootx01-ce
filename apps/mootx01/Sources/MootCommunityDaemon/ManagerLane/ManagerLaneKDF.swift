// ManagerLaneKDF.swift
//
// The PBKDF2 derivation moot-mgr runs to turn the manager lane password into the key
// behind its SCRAM verifier. Nothing here logs a password or a key.

#if canImport(CommonCrypto)
import CommonCrypto
#endif
import Foundation

/// The key derivation behind the manager lane password: PBKDF2-HMAC-SHA256,
/// 600,000 iterations, a 16-byte random salt and a 32-byte `SaltedPassword`.
public enum ManagerLaneKDF {
    /// SCRAM-SHA-256 (RFC 7677) over a PBKDF2-HMAC-SHA256 `SaltedPassword`.
    public static let algorithm = "scram-sha-256"
    /// 600,000 iterations: the OWASP 2023 figure for PBKDF2-HMAC-SHA256, so each guess
    /// at a stolen verifier costs an attacker that many HMAC rounds. The only count the
    /// lane accepts and advertises.
    public static let productionIterations = 600_000
    /// A 16-byte random salt per verifier, so no two verifiers share a derivation.
    public static let saltByteCount = 16
    /// 32 bytes, the SHA-256 output size: `SaltedPassword`, `StoredKey` and `ServerKey`.
    public static let keyByteCount = 32

    /// PBKDF2-HMAC-SHA256 of the password bytes. nil when the platform has no PBKDF2
    /// (no CommonCrypto), when `iterations` or `keyByteCount` is not positive or does
    /// not fit the C API, or when the derivation fails.
    public static func derive(
        password: Data,
        salt: Data,
        iterations: Int,
        keyByteCount: Int = keyByteCount
    ) -> Data? {
        #if canImport(CommonCrypto)
        guard keyByteCount > 0, iterations > 0, let rounds = UInt32(exactly: iterations) else { return nil }
        let passwordBytes = [UInt8](password)
        let saltBytes = [UInt8](salt)
        var key = [UInt8](repeating: 0, count: keyByteCount)
        let status = passwordBytes.withUnsafeBufferPointer { passwordBuffer in
            passwordBuffer.withMemoryRebound(to: CChar.self) { passwordChars in
                saltBytes.withUnsafeBufferPointer { saltBuffer in
                    CCKeyDerivationPBKDF(
                        CCPBKDFAlgorithm(kCCPBKDF2),
                        passwordChars.baseAddress, passwordChars.count,
                        saltBuffer.baseAddress, saltBuffer.count,
                        CCPseudoRandomAlgorithm(kCCPRFHmacAlgSHA256),
                        rounds,
                        &key, key.count
                    )
                }
            }
        }
        return status == kCCSuccess ? Data(key) : nil
        #else
        return nil
        #endif
    }

    /// `Normalize(password)`: the password's Unicode NFC form, encoded as UTF-8.
    public static func normalize(_ password: String) -> Data {
        Data(password.precomposedStringWithCanonicalMapping.utf8)
    }
}
