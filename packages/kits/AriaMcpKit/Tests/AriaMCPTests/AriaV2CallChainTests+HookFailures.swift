// AriaV2CallChainTests+HookFailures.swift: a failing transform is contained, and failing gates and ingress hooks halt or skip as declared.
import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
import ServingLib

// MARK: - Test helpers

/// A deterministic error used by test doubles. Carries a label so assertions can
/// verify which hook produced which failure.
private struct TestHookError: Error {
    let label: String
}

extension AriaV2CallChainTests {
    // MARK: 8

    @Test func aFailingTransformIsContainedAndTheChainContinues() async throws {
        let chain = try AriaV2CallChain(registrations: [
            // Transform at position 10 — throws; must not append its marker.
            AriaV2ChainRegistration(
                concernName: "failing-transform",
                egress: (position: 10, hook: .transform({ _, _, _ in
                    throw TestHookError(label: "transform-intentional")
                }))
            ),
            // Transform at position 20 — must still run after the error.
            AriaV2ChainRegistration(
                concernName: "surviving-marker",
                egress: (position: 20, hook: .transform(appendMarker("|survived")))
            )
        ])

        let ingress = await chain.runIngress(toolName: "t", arguments: .object([:]))
        let egress = await chain.runEgress(
            toolName: "t",
            result: .string("base"),
            ingressOutcome: ingress
        )

        // Failing transform's output is discarded — its marker is absent.
        // Surviving transform ran — its marker is present.
        #expect(egress.result == .string("base|survived"))
        #expect(egress.halt == .none)
        // Exactly one failure recorded, naming the failing concern and egress phase.
        #expect(egress.failures.count == 1)
        #expect(egress.failures[0].concernName == "failing-transform")
        #expect(egress.failures[0].phase == .egress)
    }

    // MARK: 9

    @Test func aFailingGateHaltsTheChainFailClosed() async throws {
        let chain = try AriaV2CallChain(registrations: [
            // Gate at position 10 — throws.
            AriaV2ChainRegistration(
                concernName: "erroring-gate",
                egress: (position: 10, hook: .gate({ _, _, _ in
                    throw TestHookError(label: "gate-intentional")
                }))
            ),
            // Transform at position 20 — must NOT run after the gate error.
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

        // Gate error halts fail-closed — payload is unmodified and late marker is absent.
        #expect(egress.result == .string("base"))
        #expect(egress.halt == .gateFailed("erroring-gate"))
        if case .string(let s) = egress.result {
            #expect(!s.contains("|late"))
        }
        // Failure recorded.
        #expect(egress.failures.count == 1)
        #expect(egress.failures[0].concernName == "erroring-gate")
        #expect(egress.failures[0].phase == .egress)
    }

    // MARK: 10

    @Test func aFailingIngressHookDiscardsItsMutationAndSkipsItsEgressPartner() async throws {
        let chain = try AriaV2CallChain(registrations: [
            // Concern whose ingress throws — mutation must be discarded, egress must not run.
            AriaV2ChainRegistration(
                concernName: "failing-ingress",
                ingress: (position: 10, hook: { _, _ in
                    throw TestHookError(label: "ingress-intentional")
                }),
                egress: (position: 10, hook: .transform(appendMarker("|failing-egress-ran")))
            ),
            // A second concern whose ingress mutates args and egress appends a marker.
            AriaV2ChainRegistration(
                concernName: "healthy",
                ingress: (position: 20, hook: { _, args in
                    guard case .object(var d) = args else { return (args, nil) }
                    d["healthy-key"] = .bool(true)
                    return (.object(d), .string("healthy-state"))
                }),
                egress: (position: 20, hook: .transform(appendMarker("|healthy-ran")))
            )
        ])

        let args: JSONValue = .object(["original": .string("yes")])
        let ingress = await chain.runIngress(toolName: "t", arguments: args)

        // Failing ingress: args unchanged (no "mutated" key), no state recorded.
        if case .object(let d) = ingress.arguments {
            #expect(d["original"] == .string("yes"))
        }
        #expect(ingress.state["failing-ingress"] == nil)
        // Healthy ingress: mutation present, state recorded.
        if case .object(let d) = ingress.arguments {
            #expect(d["healthy-key"] == .bool(true))
        }
        #expect(ingress.state["healthy"] == .some(.string("healthy-state")))
        // Ingress failure recorded.
        #expect(ingress.failures.count == 1)
        #expect(ingress.failures[0].concernName == "failing-ingress")
        #expect(ingress.failures[0].phase == .ingress)

        let egress = await chain.runEgress(
            toolName: "t",
            result: .string("base"),
            ingressOutcome: ingress
        )

        // Failing concern's egress must not have run — its marker is absent.
        if case .string(let s) = egress.result {
            #expect(!s.contains("|failing-egress-ran"))
        }
        // Healthy concern's egress ran.
        #expect(egress.result == .string("base|healthy-ran"))
        #expect(egress.halt == .none)
        #expect(egress.failures.isEmpty)
    }

    // MARK: 11

    @Test func aFailingIngressHookOfAGatingConcernHaltsFailClosed() async throws {
        let chain = try AriaV2CallChain(registrations: [
            // Gating concern whose ingress throws.
            AriaV2ChainRegistration(
                concernName: "lost-gate",
                ingress: (position: 10, hook: { _, _ in
                    throw TestHookError(label: "gate-ingress-intentional")
                }),
                egress: (position: 10, hook: .gate({ _, result, _ in .pass(result) }))
            ),
            // Later transform — must NOT run because the gate's ingress failed.
            AriaV2ChainRegistration(
                concernName: "after-gate",
                egress: (position: 20, hook: .transform(appendMarker("|after-gate-ran")))
            )
        ])

        let ingress = await chain.runIngress(toolName: "t", arguments: .object([:]))
        let egress = await chain.runEgress(
            toolName: "t",
            result: .string("base"),
            ingressOutcome: ingress
        )

        // Rule 4: failed ingress on a gating concern halts fail-closed. Payload is unmodified.
        #expect(egress.result == .string("base"))
        #expect(egress.halt == .gateFailed("lost-gate"))
        if case .string(let s) = egress.result {
            #expect(!s.contains("|after-gate-ran"))
        }
    }
}
