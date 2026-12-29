import Foundation
import Testing
@testable import MootCommunityDaemon

#if canImport(CommonCrypto)
@Suite("ManagerLaneGate+Exchange")
struct ManagerLaneGateExchangeTests {
    @Test func exchangeAuthenticatesAndProvesServer() async throws {
        let gate = managerTestGate()
        try await managerSet(gate)
        let result = try await managerLogin(gate)
        try await gate.authenticate(token: result.token)
        #expect(result.token.count == 43)
        #expect(!result.token.contains("="))
    }

    @Test func wrongProofCountsTowardThrottle() async throws {
        let gate = managerTestGate()
        try await managerSet(gate)
        for _ in 0..<5 {
            let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
            let (final, _) = try managerClientFinal(serverFirst: first.serverFirst, password: "wrong password")
            #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: first.exchange, clientFinal: final) } == .proofWrong)
        }
        #expect(await managerRefusal { _ = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)") } == .throttled(retryAfterSeconds: 30))
    }

    @Test func throttledFinishLeavesExchangeOpen() async throws {
        let clock = ManagerTestClock()
        let gate = managerTestGate(clock)
        try await managerSet(gate)
        let open = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
        let (correctFinal, _) = try managerClientFinal(serverFirst: open.serverFirst)
        clock.advance(1)
        for _ in 0..<5 {
            let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
            let (wrongFinal, _) = try managerClientFinal(serverFirst: first.serverFirst, password: "wrong password")
            #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: first.exchange, clientFinal: wrongFinal) } == .proofWrong)
        }
        for _ in 0..<2 {
            #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: open.exchange, clientFinal: correctFinal) } == .throttled(retryAfterSeconds: 30))
        }
    }

    @Test func exchangeIsSingleUseAndExpires() async throws {
        let clock = ManagerTestClock()
        let gate = managerTestGate(clock)
        try await managerSet(gate)
        let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
        let (final, _) = try managerClientFinal(serverFirst: first.serverFirst)
        _ = try await gate.finishExchange(exchange: first.exchange, clientFinal: final)
        #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: first.exchange, clientFinal: final) } == .exchangeInvalid)
        let second = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
        let (secondFinal, _) = try managerClientFinal(serverFirst: second.serverFirst)
        clock.advance(30)
        #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: second.exchange, clientFinal: secondFinal) } == .exchangeInvalid)
    }

    @Test func malformedExchangeMessagesAreRefused() async throws {
        let gate = managerTestGate()
        try await managerSet(gate)
        for first in ["y,,n=,r=\(managerClientNonce)", "n,,n=user,r=\(managerClientNonce)", "n,,n=,r=YQ==", "n,,n=,r=not-base64!"] {
            #expect(await managerRefusal { _ = try await gate.startExchange(clientFirst: first) } == .exchangeMalformed)
        }
        for final in ["c=eSws,r=wrong,p=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "c=biws,r=wrong,p=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="] {
            let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
            #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: first.exchange, clientFinal: final) } == .exchangeMalformed)
        }
    }

    @Test func seventeenthExchangeEvictsOldest() async throws {
        let gate = managerTestGate()
        try await managerSet(gate)
        var exchanges: [ManagerLaneServerFirst] = []
        for _ in 0..<17 { exchanges.append(try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")) }
        let (oldFinal, _) = try managerClientFinal(serverFirst: exchanges[0].serverFirst)
        #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: exchanges[0].exchange, clientFinal: oldFinal) } == .exchangeInvalid)
        let (newFinal, _) = try managerClientFinal(serverFirst: exchanges[16].serverFirst)
        _ = try await gate.finishExchange(exchange: exchanges[16].exchange, clientFinal: newFinal)
    }

    @Test func resetDuringStartLoadRefusesTheExchange() async throws {
        let store = ManagerHeldLoadStore()
        let random = ManagerTestRandom()
        let gate = ManagerLaneGate(store: store, iterations: 1, clock: { Date(timeIntervalSince1970: 1_000) },
                                   randomBytes: { random.bytes($0) })
        try await managerSet(gate)
        await store.holdNextLoad()
        let start = Task { try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)") }
        await store.waitUntilLoadHeld()
        try await managerSet(gate, password: "replacement-password")
        await store.release()
        #expect(await managerRefusal { _ = try await start.value } == .exchangeInvalid)
        let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
        let (final, _) = try managerClientFinal(serverFirst: first.serverFirst, password: "replacement-password")
        _ = try await gate.finishExchange(exchange: first.exchange, clientFinal: final)
    }
}

/// A verifier store whose next `load()`, once held, reads the verifier and then waits
/// until `release()`, returning what it read: a load that finished reading before a set.
actor ManagerHeldLoadStore: ManagerLaneVerifierStore {
    private var verifier: ManagerLaneVerifier?
    private var holdNext = false
    private var held: CheckedContinuation<Void, Never>?
    private var arrival: CheckedContinuation<Void, Never>?

    func holdNextLoad() { holdNext = true }

    func load() async throws -> ManagerLaneVerifier? {
        let read = verifier
        if holdNext {
            holdNext = false
            await withCheckedContinuation { continuation in
                held = continuation
                arrival?.resume()
                arrival = nil
            }
        }
        return read
    }

    func save(_ verifier: ManagerLaneVerifier) async throws { self.verifier = verifier }

    func waitUntilLoadHeld() async {
        guard held == nil else { return }
        await withCheckedContinuation { arrival = $0 }
    }

    func release() {
        held?.resume()
        held = nil
    }
}
#endif
