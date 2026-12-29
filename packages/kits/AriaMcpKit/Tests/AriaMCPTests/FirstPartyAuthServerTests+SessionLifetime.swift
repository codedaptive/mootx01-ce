// FirstPartyAuthServerTests+SessionLifetime.swift: idle and absolute expiry, and revocation by credential rotation and descriptor republication.
import Testing
import Foundation
import CryptoKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// A root provider whose credential generation can be rotated at runtime.
///
/// Needed because `FixedFirstPartyRootProvider`'s generation is a `let`: with it,
/// `session.credentialGeneration == rootProvider.credentialGeneration` is always
/// true and the revocation branch is unreachable — a check that cannot be made
/// to fail cannot be said to have been tested.
final class MutableRootProvider: FirstPartyRootProviding, @unchecked Sendable {
    private let lock = NSLock()
    private let root: [UInt8]
    private var generation: UInt64

    init(root: [UInt8], credentialGeneration: UInt64) {
        self.root = root
        self.generation = credentialGeneration
    }

    var credentialGeneration: UInt64 {
        lock.lock(); defer { lock.unlock() }
        return generation
    }

    func rotate(to value: UInt64) {
        lock.lock(); defer { lock.unlock() }
        generation = value
    }

    func installationRoot() async throws -> [UInt8] { root }
}

extension FirstPartyAuthServerTests {

    @Test("Only an accepted request refreshes the idle deadline")
    func rejectedRequestsDoNotHoldSessionOpen() async throws {
        let descriptor = Self.signedDescriptor()
        let clock = ManualClock()
        let (server, _) = Self.makeServer(descriptor: descriptor, clock: clock)
        let session = try await Self.handshake(server, descriptor: descriptor)

        // Walk to just under the idle deadline, issuing only BAD requests.
        clock.advance(FirstPartyAuthProtocol.sessionIdleTimeout - 1)
        let forged = StrictHTTPRequest(
            method: "POST", requestTarget: "/mcp/first-party",
            headers: firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: 1
            ).headers,
            body: Data(#"{"tampered":true}"#.utf8)
        )
        await #expect(throws: FirstPartyAuthError.badRequestMAC) { try await server.authenticate(forged) }

        // Past the deadline the session is gone — the rejected traffic did not
        // extend it.
        clock.advance(2)
        await #expect(throws: (any Error).self) {
            try await server.authenticate(firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: 1
            ))
        }
    }

    @Test("Absolute expiry is never refreshed by activity")
    func absoluteExpiryIsHard() async throws {
        let descriptor = Self.signedDescriptor()
        let clock = ManualClock()
        let (server, _) = Self.makeServer(descriptor: descriptor, clock: clock)
        let session = try await Self.handshake(server, descriptor: descriptor)

        // Stay active well inside the idle window the whole time.
        var sequence: UInt64 = 1
        var elapsed: UInt64 = 0
        while elapsed < FirstPartyAuthProtocol.sessionAbsoluteTimeout {
            clock.advance(600)
            elapsed += 600
            if elapsed >= FirstPartyAuthProtocol.sessionAbsoluteTimeout { break }
            _ = try? await server.authenticate(firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: sequence
            ))
            sequence += 1
        }
        clock.advance(1)
        await #expect(throws: (any Error).self) {
            try await server.authenticate(firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: sequence
            ))
        }
    }

    @Test("A credential rotation revokes live sessions on the SAME server")
    func rotationRevokesSessions() async throws {
        // Rotates the credential generation underneath ONE server that already
        // holds a live session, so the only thing that can revoke it is the
        // generation comparison in `authenticate`. A SECOND server with an
        // empty session table would reject the session for any input,
        // generation checking or not, and so would not exercise the thing this
        // case names.
        let descriptor = Self.signedDescriptor()
        let provider = MutableRootProvider(root: FirstPartyVectorFixture.fixedRoot, credentialGeneration: 1)
        let clock = ManualClock()
        let counter = RandomCounter()
        let server = FirstPartyAuthServer(
            rootProvider: provider, descriptor: descriptor, serverName: Self.serverName,
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )

        let session = try await Self.handshake(server, descriptor: descriptor)
        // Baseline: the session works before the rotation. Without this the
        // test could pass because the session never worked at all.
        let before = try await server.authenticate(firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier,
            sessionKey: session.sessionKey, sequence: 1
        ))
        #expect(before.sequence == 1)
        #expect(await server.liveSessionCount == 1)

        // Rotate. The session was minted under generation 1.
        provider.rotate(to: 2)

        await #expect(throws: FirstPartyAuthError.sessionExpired) {
            try await server.authenticate(firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: 2
            ))
        }
        // Revoked, not merely refused once — the entry is gone.
        #expect(await server.liveSessionCount == 0)
    }

    @Test("A descriptor republication revokes live sessions lazily")
    func descriptorRepublicationRevokesSessions() async throws {
        // The other half of the generation pair. Republication does not clear
        // the session table; the per-request generation check is what revokes,
        // which is exactly the branch this exercises.
        let descriptor = Self.signedDescriptor(descriptorGeneration: 1)
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)

        // Baseline: the session works against the descriptor it was minted for.
        let before = try await server.authenticate(firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier,
            sessionKey: session.sessionKey, sequence: 1
        ))
        #expect(before.sequence == 1)

        await server.republish(descriptor: Self.signedDescriptor(descriptorGeneration: 2))

        await #expect(throws: FirstPartyAuthError.sessionExpired) {
            try await server.authenticate(firstPartySignedRequest(
                sessionIdentifier: session.sessionIdentifier,
                sessionKey: session.sessionKey, sequence: 2
            ))
        }
        #expect(await server.liveSessionCount == 0)
        // Outstanding challenges are bound to the old digest and are dropped.
        #expect(await server.liveChallengeCount == 0)
    }
}
