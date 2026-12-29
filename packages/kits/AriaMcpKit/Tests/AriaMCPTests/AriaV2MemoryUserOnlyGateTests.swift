import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
import LocusKit

@Suite struct AriaV2MemoryUserOnlyGateTests {
    @Test(arguments: [
        (LocusKit.State.active,     [false, false, false, false, false, true,  false]),
        (.pending,                 [true,  true,  true,  true,  true,  true,  true]),
        (.contested,               [false, false, false, false, false, true,  false]),
        (.accepted,                [false, false, false, false, false, false, false]),
        (.superseded,              [false, false, false, false, false, true,  false]),
        (.decayed,                 [false, false, false, false, false, true,  false]),
        (.withdrawn,               [false, false, false, false, false, true,  false]),
        (.expired,                 [false, false, false, false, false, true,  false]),
        (.rejected,                [false, false, false, false, false, true,  false]),
        (.tombstoned,              [false, false, false, false, false, true,  false]),
    ])
    func proposalClassification(state: LocusKit.State, expected: [Bool]) {
        let trusts: [Trust] = [.verbatim, .observed, .imported, .canonical, .derived, .proposed, .ambient]
        for (trust, isProposal) in zip(trusts, expected) {
            #expect(AriaV2MemoryUserOnlyGate.isProposal(state: state, trust: trust) == isProposal)
        }
    }

    /// Only a context carrying `AriaV2TrustedUser` is the user; no caller id or
    /// server identity string, `"user"` included, makes it one.
    @Test(arguments: [
        ("user", "aria", false, false),
        ("", "user", false, false),
        ("  ", "user", false, false),
        ("agent", "user", false, false),
        ("first-party:abc", "aria", false, false),
        ("", "aria-mcp-server", false, false),
        ("User", "aria", false, false),
        ("user", "aria", true, true),
        ("agent", "user", true, true),
        ("first-party:abc", "aria", true, true),
        ("", "aria-mcp-server", true, true),
    ])
    func trustedUserIdentity(callerID: String, serverIdentity: String, carriesTrustedUser: Bool, expected: Bool) {
        let base = AriaV2MemoryOperationContext(estateID: UUID(), callerID: callerID, serverIdentity: serverIdentity)
        let context = carriesTrustedUser ? base.actingAsTrustedUser(AriaV2TrustedUser()) : base
        #expect(AriaV2MemoryUserOnlyGate.isTrustedUser(context) == expected)
    }

    @Test func messageConstants() {
        #expect(AriaV2MemoryUserOnlyGate.acceptMessage == "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'.")
        #expect(AriaV2MemoryUserOnlyGate.confirmMessage == "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.")
    }

    @Test func acceptRefusal() {
        let error = AriaV2MemoryUserOnlyGate.acceptRefusal()
        let message = "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."
        #expect(error.code == -32602)
        #expect(error.message == message)
        #expect(error.data == .object([
            "code": .string("invalid_argument"), "path": .string("$.mutation"), "message": .string(message),
        ]))
    }

    @Test(arguments: [("mutation", "$.mutation"), ("memory_id", "$.memory_id")])
    func confirmRefusal(path: String, expectedPath: String) {
        let error = AriaV2MemoryUserOnlyGate.confirmRefusal(path: path)
        let message = "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."
        #expect(error.code == -32602)
        #expect(error.message == message)
        #expect(error.data == .object([
            "code": .string("invalid_argument"), "path": .string(expectedPath), "message": .string(message),
        ]))
    }
}
