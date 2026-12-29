// ManagerLaneGate+Token.swift
//
// The gate's session tokens: checking a presented token and issuing a new one. A token
// is kept only as its SHA-256; nothing here logs or writes a token.

import Foundation

extension ManagerLaneGate {
    /// Checks a request's token. nil or empty refuses `.tokenMissing`; a token that is
    /// unknown, unused for more than `tokenIdleSeconds` or issued more than
    /// `tokenLifetimeSeconds` ago refuses `.tokenInvalid`, and expired tokens are dropped.
    /// A live token's last use becomes now. Not throttled and never counted.
    public func authenticate(token: String?) throws {
        guard let token, !token.isEmpty else { throw ManagerLaneRefusal.tokenMissing }
        let now = clock()
        tokens.removeAll { !Self.isLive($0, now: now) }
        guard let hash = ManagerLaneSCRAM.sha256(Data(token.utf8)),
              let index = tokens.firstIndex(where: { ManagerLaneConstantTime.equal($0.hash, hash) })
        else { throw ManagerLaneRefusal.tokenInvalid }
        tokens[index].lastUsed = now
    }

    /// A new token, kept as its SHA-256 after dropping expired tokens and, at
    /// `maximumLiveTokens`, the oldest.
    func issueToken(now: Date) throws -> String {
        let token = Self.base64URL(try draw(Self.tokenBytes))
        guard let hash = ManagerLaneSCRAM.sha256(Data(token.utf8)) else { throw ManagerLaneRefusal.unavailable }
        tokens.removeAll { !Self.isLive($0, now: now) }
        if tokens.count >= Self.maximumLiveTokens { tokens.removeFirst() }
        tokens.append(Token(hash: hash, issuedAt: now, lastUsed: now))
        return token
    }

    private static func isLive(_ token: Token, now: Date) -> Bool {
        now.timeIntervalSince(token.lastUsed) <= tokenIdleSeconds
            && now.timeIntervalSince(token.issuedAt) <= tokenLifetimeSeconds
    }
}
