// ManagerLaneSCRAM.swift
//
// The SCRAM-SHA-256 primitives of the manager lane (RFC 5802, RFC 7677): HMAC and SHA-256,
// the key schedule, the client proof and the server signature. Every function returns nil
// (or false) where the platform has no CommonCrypto, so the gate can refuse `.unavailable`.
// Nothing here logs a password, key, proof or signature.

#if canImport(CommonCrypto)
import CommonCrypto
#endif
import Foundation

public enum ManagerLaneSCRAM {
    /// HMAC-SHA256 of `message` under `key`; nil without CommonCrypto.
    public static func hmacSHA256(key: Data, message: Data) -> Data? {
        #if canImport(CommonCrypto)
        let keyBytes = [UInt8](key)
        let messageBytes = [UInt8](message)
        var out = [UInt8](repeating: 0, count: Int(CC_SHA256_DIGEST_LENGTH))
        CCHmac(CCHmacAlgorithm(kCCHmacAlgSHA256), keyBytes, keyBytes.count, messageBytes, messageBytes.count, &out)
        return Data(out)
        #else
        return nil
        #endif
    }

    /// SHA-256 of `data`; nil without CommonCrypto.
    public static func sha256(_ data: Data) -> Data? {
        #if canImport(CommonCrypto)
        let bytes = [UInt8](data)
        var out = [UInt8](repeating: 0, count: Int(CC_SHA256_DIGEST_LENGTH))
        guard let count = CC_LONG(exactly: bytes.count) else { return nil }
        CC_SHA256(bytes, count, &out)
        return Data(out)
        #else
        return nil
        #endif
    }

    /// RFC 5802 § 3: `ClientKey = HMAC(SaltedPassword, "Client Key")`,
    /// `StoredKey = SHA-256(ClientKey)`, `ServerKey = HMAC(SaltedPassword, "Server Key")`.
    public static func keys(saltedPassword: Data) -> (clientKey: Data, storedKey: Data, serverKey: Data)? {
        guard let clientKey = hmacSHA256(key: saltedPassword, message: Data("Client Key".utf8)),
              let storedKey = sha256(clientKey),
              let serverKey = hmacSHA256(key: saltedPassword, message: Data("Server Key".utf8))
        else { return nil }
        return (clientKey, storedKey, serverKey)
    }

    /// `ClientProof = ClientKey XOR HMAC(StoredKey, AuthMessage)`; nil when the
    /// signature fails or its length differs from the client key's.
    public static func clientProof(clientKey: Data, storedKey: Data, authMessage: Data) -> Data? {
        guard let signature = hmacSHA256(key: storedKey, message: authMessage),
              signature.count == clientKey.count
        else { return nil }
        return Data(zip(clientKey, signature).map { $0 ^ $1 })
    }

    /// Recovers `ClientKey = proof XOR HMAC(StoredKey, AuthMessage)` and checks that
    /// `SHA-256(ClientKey)` equals `storedKey` in constant time. False when the proof or
    /// the stored key is not 32 bytes, or when a primitive fails.
    public static func verifyProof(_ proof: Data, storedKey: Data, authMessage: Data) -> Bool {
        guard proof.count == ManagerLaneKDF.keyByteCount,
              storedKey.count == ManagerLaneKDF.keyByteCount,
              let clientKey = clientProof(clientKey: proof, storedKey: storedKey, authMessage: authMessage),
              let recovered = sha256(clientKey)
        else { return false }
        return ManagerLaneConstantTime.equal(recovered, storedKey)
    }

    /// `ServerSignature = HMAC(ServerKey, AuthMessage)`.
    public static func serverSignature(serverKey: Data, authMessage: Data) -> Data? {
        hmacSHA256(key: serverKey, message: authMessage)
    }

    /// What moot-mgr computes for a setup: the salt, `StoredKey` and `ServerKey` from
    /// `Normalize(password)` under `salt` and `iterations`. nil when a primitive fails.
    public static func makeVerifier(password: String, salt: Data, iterations: Int) -> ManagerLaneVerifier? {
        guard let salted = ManagerLaneKDF.derive(
                  password: ManagerLaneKDF.normalize(password), salt: salt, iterations: iterations),
              let keys = keys(saltedPassword: salted)
        else { return nil }
        return ManagerLaneVerifier(
            algorithm: ManagerLaneKDF.algorithm, iterations: iterations, salt: salt,
            storedKey: keys.storedKey, serverKey: keys.serverKey)
    }
}
