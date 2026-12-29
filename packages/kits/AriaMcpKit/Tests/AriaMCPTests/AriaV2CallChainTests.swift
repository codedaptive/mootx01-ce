// AriaV2CallChainTests.swift: the call chain suite: an empty chain, transforms, and each concern's ingress state reaching its own egress hook.
import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
import ServingLib

// MARK: - Suite

@Suite("ARIA v2 call chain")
struct AriaV2CallChainTests {
    // MARK: 1

    @Test func emptyChainReturnsArgumentsAndResultUnchanged() async throws {
        let chain = try AriaV2CallChain(registrations: [])
        let args: JSONValue = .object(["query": .string("x")])
        let result: JSONValue = .string("original")

        let transform = await chain.runTransform(toolName: "moot_memory_search", arguments: args)
        let ingress = await chain.runIngress(toolName: "moot_memory_search", arguments: args)
        let egress = await chain.runEgress(
            toolName: "moot_memory_search",
            result: result,
            ingressOutcome: ingress
        )

        #expect(transform.arguments == args)
        #expect(transform.failures.isEmpty)
        #expect(ingress.arguments == args)
        #expect(egress.result == result)
        #expect(egress.halt == .none)
        #expect(egress.failures.isEmpty)
        #expect(ingress.failures.isEmpty)
    }

    // MARK: 2

    // The transform phase runs before argument decode so a hook can remove a key
    // the strict decoder rejects. The ingress (record) phase runs after decode
    // and must not be used for pre-decode argument mutation.
    @Test func transformStripsKeyAndTheDecoderNeverSeesIt() async throws {
        let rawArgs: JSONValue = .object(["query": .string("x"), "echo_query": .bool(true)])

        // Half 1: decode without the chain — must fail, error must name echo_query.
        do {
            _ = try AriaV2ArgumentDecoder(rawArgs, allowedKeys: ["query"])
            #expect(Bool(false), "AriaV2ArgumentDecoder should have thrown for echo_query")
        } catch let err as JSONRPCError {
            // The invalid-argument data object carries "path": "$.echo_query".
            if let dataValue = err.data,
               case .object(let dict) = dataValue,
               let pathValue = dict["path"],
               case .string(let path) = pathValue {
                #expect(path == "$.echo_query")
            } else {
                #expect(Bool(false), "JSONRPCError.data did not carry expected path field")
            }
        } catch {
            #expect(Bool(false), "Unexpected error type thrown by AriaV2ArgumentDecoder: \(error)")
        }

        // Half 2: run transform that strips echo_query, then decode — must succeed.
        let chain = try AriaV2CallChain(registrations: [
            AriaV2ChainRegistration(
                concernName: "echo-query-stripper",
                transform: (
                    position: 10,
                    hook: { _, args in
                        guard case .object(var dict) = args else { return args }
                        dict.removeValue(forKey: "echo_query")
                        return .object(dict)
                    }
                )
            )
        ])

        let outcome = await chain.runTransform(toolName: "moot_memory_search", arguments: rawArgs)
        // The stripped arguments must decode cleanly with only "query" allowed.
        let decoder = try AriaV2ArgumentDecoder(outcome.arguments, allowedKeys: ["query"])
        // If we reach this line, decode succeeded. Verify the retained key is there.
        #expect(decoder.arguments["query"] == .string("x"))
    }

    // MARK: 3

    @Test func ingressStateReachesItsOwnEgressHookExactly() async throws {
        let sentinelState: JSONValue = .string("distinctive-sentinel-abc123")

        let chain = try AriaV2CallChain(registrations: [
            AriaV2ChainRegistration(
                concernName: "state-carrier",
                ingress: (
                    position: 10,
                    hook: { _, args in (args, sentinelState) }
                ),
                egress: (
                    position: 10,
                    hook: .transform({ _, result, state in
                        // Signal whether we received exactly the sentinel.
                        if state == sentinelState {
                            return .string("state-matched")
                        } else {
                            return .string("state-mismatch")
                        }
                    })
                )
            )
        ])

        let ingress = await chain.runIngress(
            toolName: "moot_memory_search",
            arguments: .object(["q": .string("y")])
        )
        let egress = await chain.runEgress(
            toolName: "moot_memory_search",
            result: .string("base"),
            ingressOutcome: ingress
        )

        #expect(egress.result == .string("state-matched"))
        #expect(egress.halt == .none)
        #expect(egress.failures.isEmpty)
    }

    // MARK: 4

    @Test func stateIsDeliveredOnlyToItsOwnConcern() async throws {
        let alphaState: JSONValue = .string("alpha-tag")
        let betaState: JSONValue = .string("beta-tag")

        let chain = try AriaV2CallChain(registrations: [
            AriaV2ChainRegistration(
                concernName: "alpha",
                ingress: (position: 10, hook: { _, args in (args, alphaState) }),
                egress: (position: 10, hook: .transform({ _, result, state in
                    guard case .string(let s) = result else { return result }
                    // Explicitly verify beta's tag is absent.
                    if state == .some(betaState) {
                        return .string(s + "|alpha-received-beta-state")
                    }
                    if state == .some(alphaState) {
                        return .string(s + "|alpha-ok")
                    }
                    return .string(s + "|alpha-wrong-state")
                }))
            ),
            AriaV2ChainRegistration(
                concernName: "beta",
                ingress: (position: 20, hook: { _, args in (args, betaState) }),
                egress: (position: 20, hook: .transform({ _, result, state in
                    guard case .string(let s) = result else { return result }
                    // Explicitly verify alpha's tag is absent.
                    if state == .some(alphaState) {
                        return .string(s + "|beta-received-alpha-state")
                    }
                    if state == .some(betaState) {
                        return .string(s + "|beta-ok")
                    }
                    return .string(s + "|beta-wrong-state")
                }))
            )
        ])

        let ingress = await chain.runIngress(
            toolName: "moot_memory_search",
            arguments: .object(["q": .string("y")])
        )
        let egress = await chain.runEgress(
            toolName: "moot_memory_search",
            result: .string("base"),
            ingressOutcome: ingress
        )

        #expect(egress.result == .string("base|alpha-ok|beta-ok"))
        #expect(egress.halt == .none)
        #expect(egress.failures.isEmpty)
    }
}
