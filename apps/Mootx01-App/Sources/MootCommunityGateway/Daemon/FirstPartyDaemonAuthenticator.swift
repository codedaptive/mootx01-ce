// Kept over 150 lines: authenticate(_:vector:) alone is about 260 lines and reads the
// private rootProvider, policy, exchange and randomBytes stored properties.
// macOS-only: SecCode and ServiceManagement APIs are absent from the iOS SDK. iOS is
// embedded-only (EstatePlatformCapability.embeddedOnly) and has no resident provider,
// so it needs no daemon authenticator. The whole file is guarded.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

// MARK: - First-party daemon authenticator (client half)
//
// Readiness is bound by proof, not assertion. Anything able to answer on the
// loopback endpoint could otherwise claim whatever the descriptor named; the
// steps below close that gap.
//
// The order of operations is the security argument, so it is spelled out rather
// than left to the reader:
//
//   1. Parse and bound the descriptor. Verify its MAC under a key derived from
//      the installation root. NO NETWORK TRAFFIC HAPPENS BEFORE THIS. A
//      descriptor is attacker-controlled input until its MAC verifies, and that
//      includes the endpoint field — dialing first would mean trusting an
//      unverified address to tell us where to send a credential.
//   2. Judge compatibility, fail-closed, including the exact endpoint and the
//      supported version range.
//   3. Challenge: send a nonce and the descriptor digest; verify the server's
//      proof before answering it.
//   4. Establish: send the client proof; verify the establishment proof under
//      the derived session key before any transport exists.
//   5. Only then construct an `AuthenticatedDaemonTransport` that stamps a
//      per-request MAC and verifies every response MAC before parsing.


/// Establishes an authenticated session with a resident daemon and produces a
/// transport that keeps it authenticated.
public struct FirstPartyDaemonAuthenticator: Sendable {

    /// Performs one handshake HTTP exchange.
    ///
    /// Returns the raw status, content type, and body — the authenticator does
    /// its own interpretation, because the handshake responses are not JSON-RPC
    /// and must not go through a JSON-RPC decoder.
    ///
    /// **INTERNAL test seam, not a configuration point.** Production always uses
    /// `pinnedLoopbackExchange`, which is what actually enforces the
    /// no-redirect, exact-endpoint, and response-size guarantees; an injected
    /// closure enforces none of them.
    ///
    /// Deliberately `internal`: a public seam is a public bypass, and a shipping
    /// caller outside this module must have no way to construct an authenticator
    /// that skips the pinned path. Tests reach it through `@testable import`.
    typealias HandshakeExchange = @Sendable (
        _ url: URL, _ body: Data
    ) async throws -> (status: Int, contentType: String, body: Data)

    private let rootProvider: any FirstPartyInstallationRootProviding
    private let policy: DaemonCompatibilityPolicy
    private let exchange: HandshakeExchange
    private let randomBytes: @Sendable (Int) -> [UInt8]

    /// Build an authenticator that talks to the real loopback daemon.
    ///
    /// This is the ONLY initializer production uses. It wires
    /// `pinnedLoopbackExchange`, so the no-redirect and exact-endpoint
    /// guarantees are properties of the type rather than of whatever a caller
    /// remembered to pass.
    ///
    /// - Parameters:
    ///   - rootProvider: Reads the shared installation root.
    ///   - policy: The compatibility gate. Defaults to the shipped contract.
    ///   - randomBytes: Client nonce source. Injected for determinism in tests.
    public init(
        rootProvider: any FirstPartyInstallationRootProviding,
        policy: DaemonCompatibilityPolicy = .current,
        randomBytes: @escaping @Sendable (Int) -> [UInt8] = Self.secureRandomBytes
    ) {
        self.rootProvider = rootProvider
        self.policy = policy
        self.randomBytes = randomBytes
        self.exchange = Self.pinnedLoopbackExchange
    }

    /// Build an authenticator with an injected handshake exchange.
    ///
    /// **INTERNAL, tests only.** An injected exchange bypasses
    /// `pinnedLoopbackExchange` and with it the redirect refusal, the endpoint
    /// pin, and the response cap. It is `internal` rather than public precisely
    /// so that no shipping caller can reach it: the module's public surface
    /// offers exactly one way to build an authenticator, and that way is pinned.
    init(
        rootProvider: any FirstPartyInstallationRootProviding,
        policy: DaemonCompatibilityPolicy = .current,
        randomBytes: @escaping @Sendable (Int) -> [UInt8] = Self.secureRandomBytes,
        unsafeTestExchange: @escaping HandshakeExchange
    ) {
        self.rootProvider = rootProvider
        self.policy = policy
        self.randomBytes = randomBytes
        self.exchange = unsafeTestExchange
    }

    /// Cryptographic randomness for the client nonce.
    public static let secureRandomBytes: @Sendable (Int) -> [UInt8] = { count in
        var bytes = [UInt8](repeating: 0, count: count)
        for index in bytes.indices { bytes[index] = UInt8.random(in: 0...255) }
        return bytes
    }

    /// The production handshake exchange: one POST, one response, one endpoint.
    ///
    /// Two guarantees live here rather than in the caller, because a guarantee a
    /// caller can forget is not a guarantee:
    ///
    /// 1. **The URL is re-pinned.** Only the two contracted handshake URLs are
    ///    dialed; anything else fails before a socket is opened. The
    ///    authenticator already builds them from protocol constants, so this is a
    ///    second, independent check of the same invariant.
    /// 2. **The transfer is bounded and head-gated** — see
    ///    `boundedNonRedirectingPost`, which reads the status line and headers
    ///    before deciding whether to read a body at all.
    ///
    /// Redirects are not "refused" so much as unrepresentable: this reads exactly
    /// one response and follows nothing.
    static let pinnedLoopbackExchange: HandshakeExchange = { url, body in
        // The pin is applied HERE, before any socket is opened, and the bounded
        // transfer (`boundedNonRedirectingPost`) is a separate step. Splitting them is what lets the
        // transfer's cap and cancellation be tested against a real socket on an
        // ephemeral port: the contracted port is frequently held by an actual
        // resident daemon, and a test that has to bind 4242 is a test that fails
        // on any machine where the product is running.
        let permitted = [
            ServingProfile.mootx01.challengePath,
            ServingProfile.mootx01.establishPath,
        ].map { "http://127.0.0.1:4242" + $0 }
        guard permitted.contains(url.absoluteString) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }
        return try await boundedNonRedirectingPost(url: url, body: body)
    }

    /// Run the full handshake and return a transport that stays authenticated.
    ///
    /// Schema-3 MAC path: requires both a schema-3 descriptor AND a non-nil
    /// `ProviderVersionVector`. A missing vector fails closed. The MAC is
    /// verified via `ProviderVersionVector.verifySchema3MAC`, which covers both
    /// the descriptor's macInput() contribution (length-prefixed) and the 7
    /// vector scalar fields.
    ///
    /// **Security:** `v.migrationTargetSchema` and `v.capabilityRevisions` are
    /// NOT evaluated and MUST NOT be read here. Those fields have no MAC coverage
    /// yet and are attacker-controllable on the wire. They must not become
    /// decision inputs until their MAC coverage is complete.
    ///
    /// - Parameters:
    ///   - descriptor: The published descriptor. Untrusted on entry.
    ///   - vector: The companion version vector for schema-3 descriptors.
    /// - Returns: An authenticated transport.
    public func authenticate(
        _ descriptor: DaemonDescriptor,
        vector: ProviderVersionVector?
    ) async throws -> AuthenticatedDaemonTransport {
        // GATE 1 — schema check, then authenticity, then compatibility.
        // All three before any traffic. A schema mismatch is refused first so
        // the matching MAC path is the only one attempted: the MAC input layout
        // depends on the schema.
        guard descriptor.schemaVersion == DaemonContract.schemaVersion else {
            throw FirstPartyAuthenticationError.descriptorNotAuthentic
        }
        guard let v = vector else {
            // A schema-3 descriptor without a companion vector cannot be
            // verified — the schema-3 MAC covers the vector fields.
            throw FirstPartyAuthenticationError.descriptorNotAuthentic
        }
        let root: [UInt8]
        do {
            root = try await rootProvider.installationRoot()
        } catch {
            // A missing or unreadable root is never "no authentication needed".
            throw FirstPartyAuthenticationError.rootUnavailable
        }

        // Bounds BEFORE canonicalization. `schemaVersion` and `contractRevision`
        // are `Int` on a decoded record but unsigned on the wire, and this runs
        // before the MAC verifies — so a descriptor carrying a negative one is
        // attacker-supplied input reaching an integer conversion. It has no
        // canonical encoding, so it is refused here rather than encoded.
        let canonical = Self.canonical(descriptor)
        guard canonical.hasEncodableFieldWidths else {
            throw FirstPartyAuthenticationError.descriptorNotAuthentic
        }
        // Schema-3 MAC: covers length-prefixed macInput() + the 7 vector scalar fields.
        // Do NOT call canonical.verifyMAC() here: it verifies only the macInput()
        // bytes and always returns false for a schema-3 descriptor.
        guard ServingLib.ProviderVersionVector.verifySchema3MAC(
            descriptor: canonical,
            vector: v,
            installationRoot: root,
            profile: ServingProfile.mootx01
        ) else {
            throw FirstPartyAuthenticationError.descriptorNotAuthentic
        }
        let verdict = policy.evaluate(descriptor, vector: vector)
        guard verdict == .compatible else {
            throw FirstPartyAuthenticationError.incompatibleDescriptor(verdict)
        }

        // The endpoint is only now safe to use, because only now has the record
        // naming it been proved authentic and contracted-with. The handshake
        // URLs are built from the PROTOCOL CONSTANTS rather than from the
        // descriptor, so even an authentic descriptor cannot redirect the
        // handshake somewhere the contract does not name.
        let origin = "http://127.0.0.1:4242"
        guard let endpoint = URL(string: ServingProfile.mootx01.endpoint),
              let challengeURL = URL(string: origin + ServingProfile.mootx01.challengePath),
              let establishURL = URL(string: origin + ServingProfile.mootx01.establishPath) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        let digest = canonical.digest(profile: ServingProfile.mootx01)
        let clientNonce = randomBytes(FirstPartyAuthProtocol.nonceByteCount)

        // GATE 2 — challenge. The server's proof is verified before the client
        // answers it, so a peer that cannot produce a proof never learns
        // anything it could replay.
        let challengePayload: [String: Any] = [
            "clientNonce": FirstPartyAuthProtocol.base64URLEncode(clientNonce),
            "descriptorDigest": FirstPartyAuthProtocol.base64URLEncode(digest),
        ]
        guard let challengeBody = try? JSONSerialization.data(
            withJSONObject: challengePayload, options: [.sortedKeys]
        ) else { throw FirstPartyAuthenticationError.challengeFailed }

        let challenge: (status: Int, contentType: String, body: Data)
        do {
            challenge = try await exchange(challengeURL, challengeBody)
        } catch {
            throw FirstPartyAuthenticationError.challengeFailed
        }
        // The content type is CHECKED, not merely observed. A peer that answers
        // with something other than JSON has not implemented this protocol, and
        // guessing at its bytes is how a parser ends up interpreting a payload
        // the sender never meant as one.
        guard challenge.status == 200,
              FirstPartyAuthProtocol.isExactContentType(challenge.contentType),
              let issued = FirstPartyAuthProtocol.strictJSONObject(challenge.body, expected: [
                  "sessionIdentifier", "serverNonce", "serverProof",
                  "issuedAt", "idleExpiry", "absoluteExpiry",
              ]),
              let sessionRaw = issued["sessionIdentifier"] as? String,
              let serverNonceRaw = issued["serverNonce"] as? String,
              let serverProofRaw = issued["serverProof"] as? String,
              // Total decoding: see `exactUInt64`. These three values are read
              // BEFORE the server proof can be computed, so they are the most
              // exposed input in the whole handshake.
              let issuedAt = FirstPartyAuthProtocol.exactUInt64(issued["issuedAt"]),
              let idleExpiry = FirstPartyAuthProtocol.exactUInt64(issued["idleExpiry"]),
              let absoluteExpiry = FirstPartyAuthProtocol.exactUInt64(issued["absoluteExpiry"]),
              let sessionIdentifier = FirstPartyAuthProtocol.base64URLDecode(sessionRaw),
              let serverNonce = FirstPartyAuthProtocol.base64URLDecode(serverNonceRaw),
              let serverProof = FirstPartyAuthProtocol.base64URLDecode(serverProofRaw),
              sessionIdentifier.count == FirstPartyAuthProtocol.sessionIdentifierByteCount,
              serverNonce.count == FirstPartyAuthProtocol.nonceByteCount,
              serverProof.count == FirstPartyAuthProtocol.macByteCount,
              // Ordering is part of the shape: a peer that claims an idle
              // deadline before issuance, or an absolute deadline before the
              // idle one, is describing a session that cannot exist.
              issuedAt <= idleExpiry, idleExpiry <= absoluteExpiry else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        let transcript = FirstPartyAuthProtocol.sessionTranscript(
            descriptorDigest: digest,
            providerIdentifier: canonical.providerIdentifier,
            serviceIdentifier: canonical.serviceIdentifier,
            endpoint: canonical.endpoint,
            instanceIdentifier: canonical.instanceIdentifier,
            estateIdentifier: canonical.estateIdentifier,
            binaryVersion: canonical.binaryVersion,
            descriptorSchemaVersion: canonical.schemaVersion,
            contractRevision: canonical.contractRevision,
            mcpProtocolVersion: canonical.mcpProtocolVersion,
            credentialGeneration: canonical.credentialGeneration,
            descriptorGeneration: canonical.descriptorGeneration,
            clientNonce: clientNonce,
            serverNonce: serverNonce,
            sessionIdentifier: sessionIdentifier,
            issuedAt: issuedAt,
            idleExpiry: idleExpiry,
            absoluteExpiry: absoluteExpiry,
            profile: ServingProfile.mootx01
        )
        let authKey = FirstPartyAuthProtocol.authKey(
            installationRoot: root, descriptorDigest: digest, profile: ServingProfile.mootx01
        )
        guard FirstPartyAuthProtocol.constantTimeEquals(
            FirstPartyAuthProtocol.serverProof(
                authKey: authKey, transcript: transcript, profile: ServingProfile.mootx01
            ),
            serverProof
        ) else {
            throw FirstPartyAuthenticationError.challengeFailed
        }

        // GATE 3 — establish. The establishment proof is taken under the SESSION
        // key, so verifying it is how this client learns the peer derived the
        // same key it did. No transport exists before that.
        let clientProof = FirstPartyAuthProtocol.clientProof(
            authKey: authKey, transcript: transcript, profile: ServingProfile.mootx01
        )
        let establishPayload: [String: Any] = [
            "sessionIdentifier": FirstPartyAuthProtocol.base64URLEncode(sessionIdentifier),
            "clientProof": FirstPartyAuthProtocol.base64URLEncode(clientProof),
        ]
        guard let establishBody = try? JSONSerialization.data(
            withJSONObject: establishPayload, options: [.sortedKeys]
        ) else { throw FirstPartyAuthenticationError.establishmentFailed }

        let established: (status: Int, contentType: String, body: Data)
        do {
            established = try await exchange(establishURL, establishBody)
        } catch {
            throw FirstPartyAuthenticationError.establishmentFailed
        }
        guard established.status == 200,
              FirstPartyAuthProtocol.isExactContentType(established.contentType),
              let object = FirstPartyAuthProtocol.strictJSONObject(
                  established.body, expected: ["establishmentProof"]
              ),
              let proofRaw = object["establishmentProof"] as? String,
              let establishmentProof = FirstPartyAuthProtocol.base64URLDecode(proofRaw),
              establishmentProof.count == FirstPartyAuthProtocol.macByteCount else {
            throw FirstPartyAuthenticationError.establishmentFailed
        }

        let sessionKey = FirstPartyAuthProtocol.sessionKey(
            installationRoot: root, transcript: transcript, profile: ServingProfile.mootx01
        )
        guard FirstPartyAuthProtocol.constantTimeEquals(
            FirstPartyAuthProtocol.establishmentProof(
                sessionKey: sessionKey, transcript: transcript, profile: ServingProfile.mootx01
            ),
            establishmentProof
        ) else {
            throw FirstPartyAuthenticationError.establishmentFailed
        }

        // GATE 4 — a transport, at last.
        let sequencer = FirstPartySequencer()
        let transport = HTTPTransport(
            endpoint: endpoint,
            authorize: { request in
                // Header-only, as the seam requires. The sequence is taken here
                // so it advances exactly once per outbound request.
                guard let sequence = await sequencer.next() else {
                    // Exhausted. Fail the request rather than wrap — see
                    // `FirstPartySequencer`.
                    throw FirstPartyAuthenticationError.establishmentFailed
                }
                var authorized = request
                let mac = FirstPartyAuthProtocol.requestMAC(
                    sessionKey: sessionKey,
                    sessionIdentifier: sessionIdentifier,
                    sequence: sequence,
                    method: FirstPartyAuthProtocol.requestMethod,
                    path: ServingProfile.mootx01.requestPath,
                    contentType: FirstPartyAuthProtocol.contentType,
                    body: request.httpBody ?? Data(),
                    profile: ServingProfile.mootx01
                )
                authorized.setValue(
                    "\(ServingProfile.mootx01.authorizationScheme) "
                        + FirstPartyAuthProtocol.base64URLEncode(sessionIdentifier),
                    forHTTPHeaderField: "Authorization"
                )
                authorized.setValue(
                    FirstPartyAuthProtocol.formatSequenceHeader(sequence),
                    forHTTPHeaderField: ServingProfile.mootx01.sequenceHeaderWireName
                )
                authorized.setValue(
                    FirstPartyAuthProtocol.base64URLEncode(mac),
                    forHTTPHeaderField: ServingProfile.mootx01.requestMACHeaderWireName
                )
                return authorized
            },
            verifyResponse: { sentRequest, status, contentType, headers, body in
                // Runs on RAW bytes before any parse.
                //
                // The sequence is read back off the request THIS response is
                // answering, not from the sequencer. Asking the sequencer for
                // "the current sequence" would return whichever request most
                // recently started: with two requests in flight, the response to
                // the first would be checked against the second's sequence and
                // rejected despite being authentic. Reading it off the request
                // makes the binding structural instead of timing-dependent.
                guard let rawSequence = sentRequest.value(
                    forHTTPHeaderField: ServingProfile.mootx01.sequenceHeaderWireName
                ), let sequence = FirstPartyAuthProtocol.parseSequenceHeader(rawSequence) else {
                    throw FirstPartyAuthenticationError.identityMismatch
                }
                // A missing response MAC is a failure, not a permissible
                // omission: an unauthenticated answer is exactly what this lane
                // exists to refuse.
                guard let raw = headers[ServingProfile.mootx01.responseMACHeader],
                      let presented = FirstPartyAuthProtocol.base64URLDecode(raw),
                      presented.count == FirstPartyAuthProtocol.macByteCount else {
                    throw FirstPartyAuthenticationError.identityMismatch
                }
                let expected = FirstPartyAuthProtocol.responseMAC(
                    sessionKey: sessionKey,
                    sessionIdentifier: sessionIdentifier,
                    sequence: sequence,
                    status: UInt16(status),
                    contentType: contentType,
                    body: body,
                    profile: ServingProfile.mootx01
                )
                guard FirstPartyAuthProtocol.constantTimeEquals(expected, presented) else {
                    throw FirstPartyAuthenticationError.identityMismatch
                }
            },
            redirectPolicy: .refuse
        )

        return AuthenticatedDaemonTransport(
            transport: transport,
            sessionIdentifier: FirstPartyAuthProtocol.base64URLEncode(sessionIdentifier)
        )
    }
}

#endif // os(macOS)
