// FirstPartyAuthServer+Establish.swift
import AriaMCPWire
import ServingLib

extension FirstPartyAuthServer {
    /// Step 2. Verify the client proof and promote the challenge to a session.
    ///
    /// The challenge is consumed ATOMICALLY — removed before the proof is
    /// judged — so a failed or concurrent second attempt cannot reuse it.
    ///
    /// - Returns: the establishment proof, taken under the derived session key.
    public func establish(
        sessionIdentifier: [UInt8],
        clientProof presented: [UInt8]
    ) async throws -> [UInt8] {
        let current = now()
        expireChallenges(asOf: current)

        // Single-use: remove first, judge second.
        guard let challenge = challenges.removeValue(forKey: sessionIdentifier) else {
            throw FirstPartyAuthError.unknownChallenge
        }
        guard current <= challenge.expiresAt else { throw FirstPartyAuthError.unknownChallenge }

        let root = try await rootProvider.installationRoot()
        let authKey = FirstPartyAuthProtocol.authKey(
            installationRoot: root, descriptorDigest: descriptorDigest,
            profile: .mootx01
        )
        let expected = FirstPartyAuthProtocol.clientProof(authKey: authKey, transcript: challenge.transcript, profile: .mootx01)
        guard FirstPartyAuthProtocol.constantTimeEquals(expected, presented) else {
            throw FirstPartyAuthError.badClientProof
        }

        expireSessions(asOf: current)
        guard sessions.count < FirstPartyAuthProtocol.maxSessions else {
            throw FirstPartyAuthError.capacityExhausted
        }

        let sessionKey = FirstPartyAuthProtocol.sessionKey(
            installationRoot: root, transcript: challenge.transcript,
            profile: .mootx01
        )
        sessions[sessionIdentifier] = FirstPartySession(
            sessionKey: sessionKey,
            issuedAt: challenge.issuedAt,
            absoluteExpiry: challenge.absoluteExpiry,
            idleExpiry: challenge.idleExpiry,
            replay: ReplayWindow(),
            credentialGeneration: descriptor.credentialGeneration,
            descriptorGeneration: descriptor.descriptorGeneration,
            restrictsRecallToExportable: false
        )
        return FirstPartyAuthProtocol.establishmentProof(
            sessionKey: sessionKey, transcript: challenge.transcript,
            profile: .mootx01
        )
    }
}
