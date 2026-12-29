// FirstPartyAuthServerTests+Reentrancy.swift: actor reentrancy across the root-provider suspension, revocation, and response sealing.
import Testing
import Foundation
import CryptoKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension FirstPartyAuthServerTests {

    // MARK: Actor reentrancy

    @Test("A concurrent flood cannot push the challenge table past its bound")
    func concurrentFloodRespectsChallengeBound() async throws {
        // The bound must be enforced on the RIGHT SIDE of an await: checking
        // capacity only before it lets every caller pass the guard, suspend in
        // the root provider, and insert on resume — so a table documented as
        // hard-bounded at 128 would grow to however many callers arrive. The
        // gate provider below makes that window deterministic rather than
        // hoping for a race.
        let descriptor = Self.signedDescriptor()
        let gate = RootGate()
        let provider = GatedRootProvider(root: FirstPartyVectorFixture.fixedRoot, gate: gate)
        let clock = ManualClock()
        let counter = RandomCounter()
        let server = FirstPartyAuthServer(
            rootProvider: provider, descriptor: descriptor, serverName: Self.serverName,
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )

        let attempts = FirstPartyAuthProtocol.maxChallenges * 3
        let digest = descriptor.digest(profile: .mootx01)
        let nonce = [UInt8](repeating: 0xC1, count: 32)

        // Launch every caller and let them all pile up on the suspension.
        async let outcomes: [Bool] = withTaskGroup(of: Bool.self) { group in
            for _ in 0..<attempts {
                group.addTask {
                    (try? await server.challenge(clientNonce: nonce, descriptorDigest: digest)) != nil
                }
            }
            var results: [Bool] = []
            for await result in group { results.append(result) }
            return results
        }

        // EVERY caller must be parked before the gate opens.
        //
        // Releasing after one waiter proves nothing: the gate stops suspending
        // once open, so the remaining 383 callers run to completion one at a
        // time, each observing an accurate count. That serialized order is
        // precisely the order a pre-await-only implementation survives. The bug
        // is only reachable when every caller has passed the pre-await guard
        // and is suspended simultaneously.
        let allParked = await gate.waitUntilWaiting(atLeast: attempts)
        // Without every caller parked, this test cannot distinguish a bounded
        // server from an unbounded one.
        #expect(allParked, "all callers must be parked before the gate is opened")
        #expect(await gate.waitingCount == attempts)
        await gate.open()
        let results = await outcomes

        let admitted = results.filter { $0 }.count
        // The bound holds even though every caller passed the pre-await guard.
        #expect(await server.liveChallengeCount <= FirstPartyAuthProtocol.maxChallenges)
        #expect(admitted <= FirstPartyAuthProtocol.maxChallenges)
        // And it is a bound, not a coincidence: callers beyond it were refused.
        #expect(admitted < attempts)
        #expect(admitted > 0, "a server that admits nothing would satisfy an upper bound trivially")
    }

    @Test("A republish during the suspension invalidates an in-flight challenge")
    func republishDuringAwaitRejectsStaleDigest() async throws {
        // `republish(descriptor:)` can land while a challenge is suspended in
        // the root provider. A challenge minted against the old digest would
        // produce a transcript no client could reproduce, and would outlive the
        // descriptor that justified it.
        let original = Self.signedDescriptor(descriptorGeneration: 1)
        let gate = RootGate()
        let provider = GatedRootProvider(root: FirstPartyVectorFixture.fixedRoot, gate: gate)
        let clock = ManualClock()
        let counter = RandomCounter()
        let server = FirstPartyAuthServer(
            rootProvider: provider, descriptor: original, serverName: Self.serverName,
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )

        let staleDigest = original.digest(profile: .mootx01)
        let nonce = [UInt8](repeating: 0xC1, count: 32)
        async let attempt: Bool = {
            (try? await server.challenge(clientNonce: nonce, descriptorDigest: staleDigest)) != nil
        }()

        // Wait until the caller is parked inside the provider, then move the
        // descriptor underneath it and release.
        let parked = await gate.waitUntilWaiting(atLeast: 1)
        #expect(parked, "the caller must be suspended inside the provider for this test to mean anything")
        await server.republish(descriptor: Self.signedDescriptor(descriptorGeneration: 2))
        await gate.open()

        #expect(await attempt == false, "a challenge minted against a stale digest must be refused")
        #expect(await server.liveChallengeCount == 0)
    }

    @Test("Revocation clears every session and challenge")
    func revokeAll() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        _ = try await Self.handshake(server, descriptor: descriptor)
        await server.revokeAllSessions()
        #expect(await server.liveSessionCount == 0)
        #expect(await server.liveChallengeCount == 0)
    }

    @Test("Response sealing binds status, sequence, and body")
    func responseSealing() async throws {
        let descriptor = Self.signedDescriptor()
        let (server, _) = Self.makeServer(descriptor: descriptor)
        let session = try await Self.handshake(server, descriptor: descriptor)
        let body = Data(#"{"jsonrpc":"2.0","id":1,"result":{}}"#.utf8)
        let sealed = await server.sealResponse(
            sessionIdentifier: session.sessionIdentifier, sequence: 1,
            status: 200, contentType: "application/json", body: body
        )
        #expect(sealed == FirstPartyAuthProtocol.responseMAC(
            sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
            sequence: 1, status: 200, contentType: "application/json", body: body,
            profile: .mootx01
        ))
        // An unknown session cannot be sealed for at all.
        let unknown = await server.sealResponse(
            sessionIdentifier: [UInt8](repeating: 0xAB, count: 16), sequence: 1,
            status: 200, contentType: "application/json", body: body
        )
        #expect(unknown == nil)
    }
}
