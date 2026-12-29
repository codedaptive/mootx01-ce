// FirstPartyAuthServerTests+Handshake.swift: challenge and establishment, the bounded challenge table, and credential faults.
import Testing
import Foundation
import CryptoKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension FirstPartyAuthServerTests {

    // MARK: Handshake

    @Test("A wrong descriptor digest is refused before any state is allocated")
    func challengeVerifiesDescriptorFirst() async throws {
        let (server, _) = Self.makeServer()
        await #expect(throws: FirstPartyAuthError.descriptorMismatch) {
            try await server.challenge(
                clientNonce: [UInt8](repeating: 0xC1, count: 32),
                descriptorDigest: [UInt8](repeating: 0xEE, count: 32)
            )
        }
        // The point of checking first: a peer that cannot name the active
        // descriptor must not be able to consume a slot in a bounded table.
        #expect(await server.liveChallengeCount == 0)
    }

    @Test("A full handshake establishes exactly one session")
    func handshakeEstablishesSession() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        _ = try await Self.handshake(server, descriptor: descriptor)
        #expect(await server.liveSessionCount == 1)
        // The challenge was consumed by establishment.
        #expect(await server.liveChallengeCount == 0)
    }

    @Test("A challenge is single-use")
    func challengeIsSingleUse() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)
        // Replaying establishment against the consumed challenge fails.
        await #expect(throws: FirstPartyAuthError.unknownChallenge) {
            try await server.establish(
                sessionIdentifier: session.sessionIdentifier,
                clientProof: [UInt8](repeating: 0x00, count: 32)
            )
        }
    }

    @Test("A reflected server proof does not authenticate as a client proof")
    func reflectedServerProofRejected() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let issued = try await server.challenge(
            clientNonce: [UInt8](repeating: 0xC1, count: 32),
            descriptorDigest: descriptor.digest(profile: .mootx01)
        )
        // Echo the server's own proof straight back. Distinct domains are what
        // make this fail.
        await #expect(throws: FirstPartyAuthError.badClientProof) {
            try await server.establish(
                sessionIdentifier: issued.sessionIdentifier, clientProof: issued.serverProof
            )
        }
        #expect(await server.liveSessionCount == 0)
    }

    @Test("An expired challenge cannot be established")
    func challengeExpires() async throws {
        let descriptor = Self.signedDescriptor()
        let clock = ManualClock()
        let (server, _) = Self.makeServer(descriptor: descriptor, clock: clock)
        let issued = try await server.challenge(
            clientNonce: [UInt8](repeating: 0xC1, count: 32),
            descriptorDigest: descriptor.digest(profile: .mootx01)
        )
        clock.advance(FirstPartyAuthProtocol.challengeLifetime + 1)
        await #expect(throws: FirstPartyAuthError.unknownChallenge) {
            try await server.establish(
                sessionIdentifier: issued.sessionIdentifier,
                clientProof: [UInt8](repeating: 0x01, count: 32)
            )
        }
    }

    @Test("The challenge table is bounded and refuses rather than evicting a live entry")
    func challengeTableIsBounded() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        for _ in 0..<FirstPartyAuthProtocol.maxChallenges {
            _ = try await server.challenge(
                clientNonce: [UInt8](repeating: 0xC1, count: 32),
                descriptorDigest: descriptor.digest(profile: .mootx01)
            )
        }
        #expect(await server.liveChallengeCount == FirstPartyAuthProtocol.maxChallenges)
        await #expect(throws: FirstPartyAuthError.capacityExhausted) {
            try await server.challenge(
                clientNonce: [UInt8](repeating: 0xC1, count: 32),
                descriptorDigest: descriptor.digest(profile: .mootx01)
            )
        }
        // Still exactly at capacity: nothing live was displaced to make room.
        #expect(await server.liveChallengeCount == FirstPartyAuthProtocol.maxChallenges)
    }

    // MARK: Credential faults

    @Test("Every Keychain fault is fatal and never treated as absence", arguments: [
        FirstPartyAuthError.missingEntitlement,
        FirstPartyAuthError.rootUnavailable,
        FirstPartyAuthError.rootMalformed,
        FirstPartyAuthError.keychainUnavailable,
        FirstPartyAuthError.rootSynchronizable,
    ])
    func credentialFaultsFailClosed(fault: FirstPartyAuthError) async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(
            provider: FailingFirstPartyRootProvider(error: fault), descriptor: descriptor
        )
        await #expect(throws: fault) {
            try await server.challenge(
                clientNonce: [UInt8](repeating: 0xC1, count: 32),
                descriptorDigest: descriptor.digest(profile: .mootx01)
            )
        }
        #expect(await server.liveSessionCount == 0)
    }
}
