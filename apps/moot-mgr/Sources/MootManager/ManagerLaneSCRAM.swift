// ManagerLaneSCRAM.swift
//
// The SCRAM-SHA-256 math moot-mgr uses on the manager lane (RFC 5802, RFC 7677;
// S-527): moot-mgr proves the password and the daemon proves its verifier, so the
// password never crosses the lane. Pure: no I/O, no clock, no randomness (the
// caller passes the nonce and the salt in).

import CommonCrypto
import CryptoKit
import Foundation

/// The SCRAM-SHA-256 client steps, without channel binding.
enum ManagerLaneSCRAM {
    /// The lane's one PBKDF2 count (S-527 item 1; MOOTX01_CLI_INTERFACE
    /// §5.6). A server-first message with any other count is refused before
    /// any proof is computed.
    static let iterations = 600_000
    static let saltByteCount = 16
    static let keyByteCount = 32
    /// No channel binding, no authzid.
    static let gs2Header = "n,,"
    /// base64 of `gs2Header`, the `c=` attribute of the client-final message.
    static let channelBinding = "biws"

    /// The server-first message's attributes.
    struct ServerFirst: Equatable, Sendable {
        let raw: String
        /// The combined nonce: the client's nonce followed by the server's part.
        let nonce: String
        let salt: Data
        let iterations: Int
    }

    /// PBKDF2-HMAC-SHA256 of the password's UTF-8 bytes, `keyByteCount` long. The
    /// lane's Normalize(password) is the NFC form; the caller passes it already
    /// normalized. Nil when the iteration count is out of CommonCrypto's range or
    /// the call fails.
    static func saltedPassword(password: String, salt: Data, iterations: Int) -> Data? {
        guard let rounds = UInt32(exactly: iterations), rounds > 0 else { return nil }
        let passwordBytes = Array(password.utf8)
        var derived = [UInt8](repeating: 0, count: keyByteCount)
        let status = passwordBytes.withUnsafeBufferPointer { passwordBuffer in
            passwordBuffer.withMemoryRebound(to: CChar.self) { passwordChars in
                salt.withUnsafeBytes { saltBuffer in
                    CCKeyDerivationPBKDF(
                        CCPBKDFAlgorithm(kCCPBKDF2),
                        passwordChars.baseAddress, passwordChars.count,
                        saltBuffer.bindMemory(to: UInt8.self).baseAddress, saltBuffer.count,
                        CCPseudoRandomAlgorithm(kCCPRFHmacAlgSHA256), rounds,
                        &derived, derived.count)
                }
            }
        }
        return status == kCCSuccess ? Data(derived) : nil
    }

    /// ClientKey = HMAC(SaltedPassword, "Client Key"), StoredKey = SHA256(ClientKey),
    /// ServerKey = HMAC(SaltedPassword, "Server Key").
    static func keys(saltedPassword: Data) -> ManagerLaneKeys {
        let clientKey = hmac(key: saltedPassword, message: "Client Key")
        return ManagerLaneKeys(
            clientKey: clientKey,
            storedKey: Data(SHA256.hash(data: clientKey)),
            serverKey: hmac(key: saltedPassword, message: "Server Key"))
    }

    /// "n=<saslname>,r=<nonce>". The lane's username is empty (S-527 item 1).
    static func clientFirstBare(username: String = "", nonce: String) -> String {
        let saslname = username
            .replacingOccurrences(of: "=", with: "=3D")
            .replacingOccurrences(of: ",", with: "=2C")
        return "n=\(saslname),r=\(nonce)"
    }

    /// Parse "r=<nonce>,s=<salt>,i=<count>[,extensions]". The nonce must extend the
    /// client's; a mandatory extension (a leading "m=") or any malformed attribute
    /// is `.badResponse`.
    static func parseServerFirst(_ raw: String, clientNonce: String) throws(ManagerLaneError) -> ServerFirst {
        let parts = raw.split(separator: ",", omittingEmptySubsequences: false)
        guard parts.count >= 3,
              let nonce = value(parts[0], "r"),
              nonce.hasPrefix(clientNonce), nonce.count > clientNonce.count,
              let saltText = value(parts[1], "s"),
              let salt = Data(base64Encoded: saltText), !salt.isEmpty,
              let countText = value(parts[2], "i"),
              let count = Int(countText), count > 0
        else { throw .badResponse }
        return ServerFirst(raw: raw, nonce: nonce, salt: salt, iterations: count)
    }

    /// Refuse any count but the lane's own, before any proof exists. A lower count
    /// is a weaker verifier; the lane has no other count, so a higher one is refused too.
    static func checkPolicy(_ serverFirst: ServerFirst) throws(ManagerLaneError) {
        guard serverFirst.iterations == iterations else { throw .weakVerifier }
    }

    /// The client-final message and the server signature the daemon must answer with.
    static func clientFinal(keys: ManagerLaneKeys, clientFirstBare: String, serverFirst: ServerFirst) -> (message: String, serverSignature: Data) {
        let withoutProof = "c=\(channelBinding),r=\(serverFirst.nonce)"
        let authMessage = "\(clientFirstBare),\(serverFirst.raw),\(withoutProof)"
        let clientSignature = hmac(key: keys.storedKey, message: authMessage)
        let proof = Data(zip(keys.clientKey, clientSignature).map { $0 ^ $1 })
        return ("\(withoutProof),p=\(proof.base64EncodedString())", hmac(key: keys.serverKey, message: authMessage))
    }

    /// Accept only "v=<base64>" equal to `expected`, compared in constant time.
    /// A server error ("e=..."), a missing or garbled verifier, or a mismatch is
    /// `.daemonNotVerified`.
    static func verifyServerFinal(_ raw: String, expected: Data) throws(ManagerLaneError) {
        guard let first = raw.split(separator: ",", omittingEmptySubsequences: false).first,
              let text = value(first, "v"),
              let signature = Data(base64Encoded: text),
              constantTimeEqual(signature, expected)
        else { throw .daemonNotVerified }
    }

    private static func value(_ attribute: Substring, _ name: Character) -> String? {
        guard attribute.count >= 2, attribute.first == name,
              attribute[attribute.index(after: attribute.startIndex)] == "=" else { return nil }
        return String(attribute.dropFirst(2))
    }

    private static func hmac(key: Data, message: String) -> Data {
        Data(HMAC<SHA256>.authenticationCode(for: Data(message.utf8), using: SymmetricKey(data: key)))
    }

    /// Lengths are public; the bytes are compared without an early exit.
    private static func constantTimeEqual(_ lhs: Data, _ rhs: Data) -> Bool {
        guard lhs.count == rhs.count else { return false }
        return zip(lhs, rhs).reduce(UInt8(0)) { $0 | ($1.0 ^ $1.1) } == 0
    }
}
