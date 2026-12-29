// AriaV2CallChainTests+EgressOrderAndGates.swift: egress hooks run in declared order, and a gate either skips later hooks or lets the chain complete.
import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire

extension AriaV2CallChainTests {
    // MARK: 5

    @Test func egressHooksRunInDeclaredOrderNotTextualOrder() async throws {
        // Part A: register concern "hi" (position 20) before concern "lo" (position 10)
        // in textual order. Assert declared order wins: "lo" marker appears before "hi".
        let chainA = try AriaV2CallChain(registrations: [
            // Textually first, declared position 20 — should run SECOND.
            AriaV2ChainRegistration(
                concernName: "hi",
                egress: (position: 20, hook: .transform(appendMarker("|hi")))
            ),
            // Textually second, declared position 10 — should run FIRST.
            AriaV2ChainRegistration(
                concernName: "lo",
                egress: (position: 10, hook: .transform(appendMarker("|lo")))
            )
        ])

        let ingressA = await chainA.runIngress(toolName: "t", arguments: .object([:]))
        let egressA = await chainA.runEgress(toolName: "t", result: .string("base"), ingressOutcome: ingressA)
        // lo runs first (position 10), hi runs second (position 20).
        #expect(egressA.result == .string("base|lo|hi"))

        // Part B: same names, positions unchanged — textual order is now "lo" before "hi".
        // This is the control: positions are identical to Part A, only the declaration
        // order is inverted. The expected result must be the same, isolating textual
        // order as a variable that has no effect on run order.
        let chainB = try AriaV2CallChain(registrations: [
            // Textually first, declared position 10 — should run FIRST.
            AriaV2ChainRegistration(
                concernName: "lo",
                egress: (position: 10, hook: .transform(appendMarker("|lo")))
            ),
            // Textually second, declared position 20 — should run SECOND.
            AriaV2ChainRegistration(
                concernName: "hi",
                egress: (position: 20, hook: .transform(appendMarker("|hi")))
            )
        ])

        let ingressB = await chainB.runIngress(toolName: "t", arguments: .object([:]))
        let egressB = await chainB.runEgress(toolName: "t", result: .string("base"), ingressOutcome: ingressB)
        // lo has position 10, hi has position 20 — same order as A.
        #expect(egressB.result == .string("base|lo|hi"))

        // Part C: chainB registrations in same textual order but swap the positions,
        // so now "lo" is at 20 and "hi" is at 10. Order should flip to hi-then-lo.
        let chainC = try AriaV2CallChain(registrations: [
            // Textually first, declared position 20 — should run SECOND.
            AriaV2ChainRegistration(
                concernName: "lo",
                egress: (position: 20, hook: .transform(appendMarker("|lo")))
            ),
            // Textually second, declared position 10 — should run FIRST.
            AriaV2ChainRegistration(
                concernName: "hi",
                egress: (position: 10, hook: .transform(appendMarker("|hi")))
            )
        ])

        let ingressC = await chainC.runIngress(toolName: "t", arguments: .object([:]))
        let egressC = await chainC.runEgress(toolName: "t", result: .string("base"), ingressOutcome: ingressC)
        // hi has position 10, lo has position 20 — flipped.
        #expect(egressC.result == .string("base|hi|lo"))
    }

    // MARK: 6

    @Test func aFiringGateSkipsEveryLaterEgressHook() async throws {
        let chain = try AriaV2CallChain(registrations: [
            // Gate at position 10 — fires.
            AriaV2ChainRegistration(
                concernName: "guard",
                egress: (position: 10, hook: .gate({ _, result, _ in
                    .halt(.string("halted-by-guard"))
                }))
            ),
            // Transform at position 20 — must NOT run after the gate fires.
            AriaV2ChainRegistration(
                concernName: "late-marker",
                egress: (position: 20, hook: .transform(appendMarker("|late")))
            )
        ])

        let ingress = await chain.runIngress(toolName: "t", arguments: .object([:]))
        let egress = await chain.runEgress(
            toolName: "t",
            result: .string("base"),
            ingressOutcome: ingress
        )

        // The gate fired — result is the halted payload, late marker must be absent.
        #expect(egress.result == .string("halted-by-guard"))
        #expect(egress.halt == .gateFired("guard"))
        if case .string(let s) = egress.result {
            #expect(!s.contains("|late"))
        }
        #expect(egress.failures.isEmpty)
    }

    // MARK: 7

    @Test func aPassingGateLetsTheChainComplete() async throws {
        let chain = try AriaV2CallChain(registrations: [
            // Gate at position 10 — passes.
            AriaV2ChainRegistration(
                concernName: "permissive-guard",
                egress: (position: 10, hook: .gate({ _, result, _ in
                    .pass(result)
                }))
            ),
            // Transform at position 20 — must run.
            AriaV2ChainRegistration(
                concernName: "late-marker",
                egress: (position: 20, hook: .transform(appendMarker("|late")))
            )
        ])

        let ingress = await chain.runIngress(toolName: "t", arguments: .object([:]))
        let egress = await chain.runEgress(
            toolName: "t",
            result: .string("base"),
            ingressOutcome: ingress
        )

        #expect(egress.result == .string("base|late"))
        #expect(egress.halt == .none)
        #expect(egress.failures.isEmpty)
    }
}
