// ManagerLaneGate+Exchange.swift
//
// The gate's two-step SCRAM-SHA-256 exchange: `startExchange` answers the client's first
// message and `finishExchange` checks its proof and issues a token. Nothing here logs a
// nonce, proof or key.

import Foundation

extension ManagerLaneGate {
    /// Starts an exchange from `clientFirst`, exactly `n,,n=,r=<client nonce>`.
    ///
    /// Checks in order: a lockout refuses `.throttled`; unavailable primitives refuse
    /// `.unavailable`; a `clientFirst` out of form refuses `.exchangeMalformed`; no
    /// stored verifier refuses `.passwordNotSet` (a store error is rethrown); a set that
    /// completed while the verifier was loading refuses `.exchangeInvalid`, so no
    /// exchange holds a replaced verifier. None is counted. The exchange is remembered
    /// for `exchangeLifetimeSeconds`.
    public func startExchange(clientFirst: String) async throws -> ManagerLaneServerFirst {
        try refuseIfThrottled(now: clock())
        try Self.requirePrimitives()
        guard let clientNonce = Self.text(clientFirst, after: "n,,n=,r="), Self.isClientNonce(clientNonce) else {
            throw ManagerLaneRefusal.exchangeMalformed
        }
        let loadGeneration = generation
        guard let verifier = try await store.load() else { throw ManagerLaneRefusal.passwordNotSet }
        guard generation == loadGeneration else { throw ManagerLaneRefusal.exchangeInvalid }
        let nonce = clientNonce + (try draw(Self.serverNonceBytes)).base64EncodedString()
        let id = Self.base64URL(try draw(Self.exchangeIDBytes))
        let serverFirst = "r=\(nonce),s=\(verifier.salt.base64EncodedString()),i=\(iterations)"
        let now = clock()
        exchanges.removeAll { $0.expiresAt <= now }
        if exchanges.count >= Self.maximumOpenExchanges { exchanges.removeFirst() }
        exchanges.append(Exchange(
            id: id, clientFirstBare: "n=,r=\(clientNonce)", serverFirst: serverFirst, nonce: nonce,
            verifier: verifier, expiresAt: now.addingTimeInterval(Self.exchangeLifetimeSeconds)))
        return ManagerLaneServerFirst(exchange: id, serverFirst: serverFirst)
    }

    /// Finishes an exchange with `clientFinal`, exactly
    /// `c=biws,r=<combined nonce>,p=<base64 proof of 32 bytes>`.
    ///
    /// Checks in order: a lockout refuses `.throttled` and leaves the exchange open; the
    /// exchange is then taken and removed, whatever follows, and an unknown or lapsed
    /// one refuses `.exchangeInvalid`; unavailable primitives refuse `.unavailable`; a
    /// `clientFinal` out of form refuses `.exchangeMalformed`; a proof that does not
    /// verify refuses `.proofWrong`, the only counted refusal here. On success a token is
    /// issued and the throttle resets.
    public func finishExchange(exchange: String, clientFinal: String) async throws -> ManagerLaneServerFinal {
        let now = clock()
        try refuseIfThrottled(now: now)
        guard let index = exchanges.firstIndex(where: { $0.id == exchange }) else {
            throw ManagerLaneRefusal.exchangeInvalid
        }
        let open = exchanges.remove(at: index)
        guard now < open.expiresAt else { throw ManagerLaneRefusal.exchangeInvalid }
        try Self.requirePrimitives()
        let withoutProof = "c=biws,r=\(open.nonce)"
        guard let proofText = Self.text(clientFinal, after: withoutProof + ",p="),
              let proof = Data(base64Encoded: proofText), proof.count == ManagerLaneKDF.keyByteCount
        else { throw ManagerLaneRefusal.exchangeMalformed }
        let authMessage = Data("\(open.clientFirstBare),\(open.serverFirst),\(withoutProof)".utf8)
        // The signature is computed before the proof is checked, so a primitive failing
        // refuses `.unavailable` and is never counted as a wrong proof.
        guard let signature = ManagerLaneSCRAM.serverSignature(serverKey: open.verifier.serverKey, authMessage: authMessage)
        else { throw ManagerLaneRefusal.unavailable }
        guard ManagerLaneSCRAM.verifyProof(proof, storedKey: open.verifier.storedKey, authMessage: authMessage) else {
            throttle.recordFailure(now: now)
            throw ManagerLaneRefusal.proofWrong
        }
        let token = try issueToken(now: now)
        throttle.recordSuccess()
        return ManagerLaneServerFinal(
            serverFinal: "v=\(signature.base64EncodedString())", token: token, expiresIn: Int(Self.tokenIdleSeconds))
    }

    /// A nonce with no `,` that is base64 of at least `clientNonceMinimumBytes` bytes.
    private static func isClientNonce(_ nonce: String) -> Bool {
        guard !nonce.contains(","), let bytes = Data(base64Encoded: nonce) else { return false }
        return bytes.count >= clientNonceMinimumBytes
    }

    /// What follows `prefix` in `text`, compared byte for byte, or nil when `text` does
    /// not start with it.
    private static func text(_ text: String, after prefix: String) -> String? {
        guard text.utf8.starts(with: prefix.utf8) else { return nil }
        return String(decoding: text.utf8.dropFirst(prefix.utf8.count), as: UTF8.self)
    }
}
