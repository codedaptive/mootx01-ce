// FirstPartyAuthServer+Challenge.swift
import AriaMCPWire
import ServingLib

extension FirstPartyAuthServer {
    // MARK: Handshake

    /// Step 1. Verify the presented descriptor digest, allocate a nonce and an
    /// opaque session identifier, and record a single-use challenge.
    ///
    /// The digest is checked BEFORE anything is allocated: a peer that does not
    /// already know the active descriptor must not be able to consume a slot in
    /// a bounded table.
    ///
    /// - Returns: the server nonce, session identifier, timestamps, and the
    ///   server proof.
    public func challenge(
        clientNonce: [UInt8],
        descriptorDigest presented: [UInt8]
    ) async throws -> (
        sessionIdentifier: [UInt8], serverNonce: [UInt8],
        issuedAt: UInt64, idleExpiry: UInt64, absoluteExpiry: UInt64,
        serverProof: [UInt8]
    ) {
        guard clientNonce.count == FirstPartyAuthProtocol.nonceByteCount else {
            throw FirstPartyAuthError.malformedCredentials
        }
        // FIRST gate, before any key work: a peer that cannot name the active
        // descriptor must not be able to make this actor touch the Keychain.
        guard FirstPartyAuthProtocol.constantTimeEquals(presented, descriptorDigest) else {
            throw FirstPartyAuthError.descriptorMismatch
        }
        expireChallenges(asOf: now())
        guard challenges.count < FirstPartyAuthProtocol.maxChallenges else {
            throw FirstPartyAuthError.capacityExhausted
        }

        // SUSPENSION POINT. An actor is reentrant across `await`: other calls
        // run here. Nothing checked above still holds on the other side.
        let root = try await rootProvider.installationRoot()

        // SECOND gate, after the suspension, immediately before allocation.
        // Everything from here to the insert is synchronous, so this block is
        // atomic with respect to other calls on this actor.
        //
        // Re-checking capacity is not belt-and-braces: without it, N concurrent
        // unauthenticated callers all pass the pre-await guard, all suspend, and
        // all insert on resume — so a table documented as hard-bounded at 128
        // grows to N. The bound was enforced at the wrong side of an await.
        let current = now()
        expireChallenges(asOf: current)
        guard challenges.count < FirstPartyAuthProtocol.maxChallenges else {
            throw FirstPartyAuthError.capacityExhausted
        }
        // Re-validate against the LIVE descriptor. `republish(descriptor:)` can
        // land during the suspension, and a challenge minted against a digest
        // that is no longer current would produce a transcript no client could
        // ever reproduce — and would outlive the descriptor that justified it.
        guard FirstPartyAuthProtocol.constantTimeEquals(presented, descriptorDigest) else {
            throw FirstPartyAuthError.descriptorMismatch
        }

        // Snapshot the descriptor and its digest together, so the transcript is
        // built from one coherent record rather than from fields read across
        // several statements.
        let activeDescriptor = descriptor
        let activeDigest = descriptorDigest

        let serverNonce = randomBytes(FirstPartyAuthProtocol.nonceByteCount)
        let sessionIdentifier = randomBytes(FirstPartyAuthProtocol.sessionIdentifierByteCount)
        let idleExpiry = current + FirstPartyAuthProtocol.sessionIdleTimeout
        let absoluteExpiry = current + FirstPartyAuthProtocol.sessionAbsoluteTimeout

        let transcript = FirstPartyAuthProtocol.sessionTranscript(
            descriptorDigest: activeDigest,
            providerIdentifier: activeDescriptor.providerIdentifier,
            serviceIdentifier: activeDescriptor.serviceIdentifier,
            endpoint: activeDescriptor.endpoint,
            instanceIdentifier: activeDescriptor.instanceIdentifier,
            estateIdentifier: activeDescriptor.estateIdentifier,
            binaryVersion: activeDescriptor.binaryVersion,
            descriptorSchemaVersion: activeDescriptor.schemaVersion,
            contractRevision: activeDescriptor.contractRevision,
            mcpProtocolVersion: activeDescriptor.mcpProtocolVersion,
            credentialGeneration: activeDescriptor.credentialGeneration,
            descriptorGeneration: activeDescriptor.descriptorGeneration,
            clientNonce: clientNonce,
            serverNonce: serverNonce,
            sessionIdentifier: sessionIdentifier,
            issuedAt: current,
            idleExpiry: idleExpiry,
            absoluteExpiry: absoluteExpiry,
            profile: .mootx01
        )

        challenges[sessionIdentifier] = FirstPartyChallenge(
            sessionIdentifier: sessionIdentifier,
            clientNonce: clientNonce,
            serverNonce: serverNonce,
            transcript: transcript,
            issuedAt: current,
            idleExpiry: idleExpiry,
            absoluteExpiry: absoluteExpiry,
            expiresAt: current + FirstPartyAuthProtocol.challengeLifetime
        )

        let authKey = FirstPartyAuthProtocol.authKey(
            installationRoot: root, descriptorDigest: activeDigest,
            profile: .mootx01
        )
        return (
            sessionIdentifier, serverNonce, current, idleExpiry, absoluteExpiry,
            FirstPartyAuthProtocol.serverProof(authKey: authKey, transcript: transcript, profile: .mootx01)
        )
    }
}
