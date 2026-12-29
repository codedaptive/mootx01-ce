// FirstPartyInProcessProviderTests+CompatibilityTuples.swift: the current, legacy 1.0, prior 1.1.0 and 1.2.0 compatibility tuples on both paths.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import ServingLib
@testable import AriaMCP

extension FirstPartyInProcessProviderTests {

    // MARK: - Current tuple

    @Test("the current tuple dispatches once, with the same result on both paths")
    func currentTupleDispatchesEquallyOnBothPaths() async throws {
        let outcomes = try await runBothPaths(
            name: "moot_file_memory",
            arguments: captureArguments,
            compatibility: FirstPartyInProcessProvider.compatibility)

        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry == .dispatched(.object([
            "source": .string("recording"),
            "tool": .string("moot_file_memory"),
        ])))
        #expect(outcomes.daemonCalls == outcomes.entryCalls)
        #expect(outcomes.entryCalls.count == 1)
    }

    // MARK: - Compatibility refusals

    @Test("a nil compatibility record is refused with the same invalidParams on both paths")
    func nilCompatibilityIsRefusedIdentically() async throws {
        let outcomes = try await runBothPaths(
            name: "moot_file_memory",
            arguments: captureArguments,
            compatibility: nil)

        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry == .refused(stableRefusal))
        #expect(outcomes.entryCalls.isEmpty, "the refusal must precede dispatch")
    }

    @Test("a wrong digest and the five-key discovery object are refused identically on both paths")
    func mismatchedCompatibilityIsRefusedIdentically() async throws {
        let wrongDigest: JSONValue = .object([
            "contract_version": .string(FirstPartyProviderCatalog.contractVersion),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string("deadbeef"),
        ])
        let vectors: [(label: String, compatibility: JSONValue)] = [
            ("wrong digest", wrongDigest),
            ("five-key discovery", FirstPartyProviderCatalog.discovery.jsonValue),
        ]
        for vector in vectors {
            let outcomes = try await runBothPaths(
                name: "moot_file_memory",
                arguments: captureArguments,
                compatibility: vector.compatibility)

            #expect(outcomes.daemon == outcomes.entry, "\(vector.label)")
            #expect(outcomes.entry == .refused(stableRefusal), "\(vector.label)")
            #expect(outcomes.entryCalls.isEmpty, "\(vector.label): the refusal must precede dispatch")
        }
    }

    // MARK: - Legacy 1.0 tuple

    @Test("a legacy tuple with an argument its grammar does not declare is refused identically")
    func legacyUndeclaredArgumentIsRefusedIdentically() async throws {
        // `filter` was added by the 1.1.0 grammar, not declared by the 1.0
        // grammar (FirstPartyProviderCatalogTests pins that refusal).
        let outcomes = try await runBothPaths(
            name: "moot_recall_precise",
            arguments: .object([
                "query": .string("lake path"),
                "filter": .string("exportable"),
            ]),
            compatibility: legacyCompatibility)

        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry.refusal != nil, "the 1.0 grammar must refuse the undeclared argument")
        #expect(outcomes.entryCalls.isEmpty, "the refusal must precede dispatch")
    }

    @Test("a legacy tuple with non-object arguments is refused with invalidParams on both paths")
    func legacyNonObjectArgumentsAreRefusedIdentically() async throws {
        let outcomes = try await runBothPaths(
            name: "moot_memory_get",
            arguments: .array([.string("11111111-2222-3333-4444-555555555555")]),
            compatibility: legacyCompatibility)

        let expected = JSONRPCError(
            code: JSONRPCErrorCode.invalidParams,
            message: "tools/call arguments must be an object")
        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry == .refused(expected))
        #expect(outcomes.entryCalls.isEmpty, "the refusal must precede dispatch")
    }

    @Test("a legacy tuple with a declared argument dispatches the same result on both paths")
    func legacyDeclaredArgumentDispatchesEquallyOnBothPaths() async throws {
        let outcomes = try await runBothPaths(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string("11111111-2222-3333-4444-555555555555")]),
            compatibility: legacyCompatibility)

        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry.refusal == nil)
        #expect(outcomes.daemonCalls == outcomes.entryCalls)
        #expect(outcomes.entryCalls.count == 1)
    }

    // MARK: - Prior 1.1.0 tuple

    @Test("a 1.1.0 tuple asking the list for filter exportable is refused identically, and only that tuple is")
    func priorTupleRefusesExportableListFilterIdentically() async throws {
        let outcomes = try await runBothPaths(
            name: "moot_memory_list",
            arguments: .object(["wing": .string("main"), "filter": .string("exportable")]),
            compatibility: priorCompatibility)

        let refusal = try #require(outcomes.entry.refusal, "the 1.1.0 grammar must refuse the 1.2.0 selector")
        #expect(outcomes.daemon == outcomes.entry)
        #expect(refusal.code == JSONRPCErrorCode.invalidParams)
        #expect(refusal.message == "filter 'exportable' requires FirstPartyProvider 1.2.0")
        #expect(outcomes.daemonCalls.isEmpty, "the refusal must precede dispatch on the daemon path")
        #expect(outcomes.entryCalls.isEmpty, "the refusal must precede dispatch on the in-process path")

        // Controls: the refusal belongs to the 1.1.0 tuple and to the value.
        // The same tuple admits the selector it declares, and the current
        // tuple admits `exportable`, so a refusal that fired for any other
        // reason (the wing, the tool, the harness) would show here.
        let declared = try await runBothPaths(
            name: "moot_memory_list",
            arguments: .object(["wing": .string("main"), "filter": .string("missing_subject")]),
            compatibility: priorCompatibility)
        #expect(declared.daemon == declared.entry)
        #expect(declared.entry.refusal == nil)
        #expect(declared.daemonCalls == declared.entryCalls)
        #expect(declared.entryCalls.count == 1)

        let current = try await runBothPaths(
            name: "moot_memory_list",
            arguments: .object(["wing": .string("main"), "filter": .string("exportable")]),
            compatibility: FirstPartyInProcessProvider.compatibility)
        #expect(current.daemon == current.entry)
        #expect(current.entry.refusal == nil)
        #expect(current.daemonCalls == current.entryCalls)
        #expect(current.entryCalls.count == 1)
    }

    @Test("a 1.1.0 tuple with non-object arguments is refused with invalidParams on both paths")
    func priorTupleNonObjectArgumentsAreRefusedIdentically() async throws {
        let outcomes = try await runBothPaths(
            name: "moot_memory_get",
            arguments: .array([.string("11111111-2222-3333-4444-555555555555")]),
            compatibility: priorCompatibility)

        let expected = JSONRPCError(
            code: JSONRPCErrorCode.invalidParams,
            message: "tools/call arguments must be an object")
        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry == .refused(expected))
        #expect(outcomes.daemonCalls.isEmpty, "the refusal must precede dispatch on the daemon path")
        #expect(outcomes.entryCalls.isEmpty, "the refusal must precede dispatch on the in-process path")
    }

    @Test("a 1.1.0 tuple with a declared argument dispatches the same result on both paths")
    func priorTupleDeclaredArgumentDispatchesEquallyOnBothPaths() async throws {
        let arguments: JSONValue = .object(["memory_id": .string("11111111-2222-3333-4444-555555555555")])
        let outcomes = try await runBothPaths(
            name: "moot_memory_get",
            arguments: arguments,
            compatibility: priorCompatibility)

        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry == .dispatched(.object([
            "source": .string("recording"),
            "tool": .string("moot_memory_get"),
        ])))
        #expect(outcomes.daemonCalls == outcomes.entryCalls)
        #expect(outcomes.entryCalls.count == 1)
        #expect(outcomes.entryCalls.first?.arguments == arguments, "dispatch receives the caller's arguments unchanged")
    }

    @Test("an argument the 1.1.0 grammar added is admitted on 1.1.0 and refused on 1.0.0, on both paths")
    func argumentGateIsPerTuple() async throws {
        // `filter` on moot_recall_precise is in the 1.0.0 grammar's refused
        // additions (FirstPartyProviderCatalog.validateArguments); the 1.1.0
        // grammar declares it. Only the tuple differs between the two runs.
        let arguments: JSONValue = .object([
            "query": .string("lake path"),
            "filter": .string("exportable"),
        ])

        let prior = try await runBothPaths(
            name: "moot_recall_precise",
            arguments: arguments,
            compatibility: priorCompatibility)
        #expect(prior.daemon == prior.entry)
        #expect(prior.entry == .dispatched(.object([
            "source": .string("recording"),
            "tool": .string("moot_recall_precise"),
        ])))
        #expect(prior.daemonCalls == prior.entryCalls)
        #expect(prior.entryCalls.count == 1)
        #expect(prior.entryCalls.first?.arguments == arguments)

        let legacy = try await runBothPaths(
            name: "moot_recall_precise",
            arguments: arguments,
            compatibility: legacyCompatibility)
        let refusal = try #require(legacy.entry.refusal, "the 1.0.0 grammar must refuse the 1.1.0 addition")
        #expect(legacy.daemon == legacy.entry)
        #expect(refusal.code == JSONRPCErrorCode.invalidParams)
        #expect(refusal.message == "Argument(s) filter require FirstPartyProvider 1.1.0.")
        #expect(legacy.daemonCalls.isEmpty, "the refusal must precede dispatch on the daemon path")
        #expect(legacy.entryCalls.isEmpty, "the refusal must precede dispatch on the in-process path")
    }

    @Test("a 1.1.0 version paired with another tuple's digest is refused before dispatch on both paths")
    func priorVersionWithWrongDigestIsRefusedIdentically() async throws {
        // The tuple is matched as a pair: the 1.1.0 version admits only the
        // 1.1.0 digest, never a made-up digest or another tuple's.
        let vectors: [(label: String, digest: String)] = [
            ("wrong digest", "deadbeef"),
            ("current digest", FirstPartyProviderCatalog.capabilityDigest),
            ("legacy digest", FirstPartyProviderCatalog.legacyCapabilityDigest),
        ]
        for vector in vectors {
            let compatibility: JSONValue = .object([
                "contract_version": .string(FirstPartyProviderCatalog.priorContractVersion),
                "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
                "capability_digest": .string(vector.digest),
            ])
            let outcomes = try await runBothPaths(
                name: "moot_memory_get",
                arguments: .object(["memory_id": .string("11111111-2222-3333-4444-555555555555")]),
                compatibility: compatibility)

            #expect(outcomes.daemon == outcomes.entry, "\(vector.label)")
            #expect(outcomes.entry == .refused(stableRefusal), "\(vector.label)")
            #expect(outcomes.daemonCalls.isEmpty, "\(vector.label): the refusal must precede dispatch on the daemon path")
            #expect(outcomes.entryCalls.isEmpty, "\(vector.label): the refusal must precede dispatch on the in-process path")
        }
    }

    @Test func version12RefusesNewOperationsOnBothAdmissionPaths() async throws {
        let compatibility: JSONValue = .object([
            "contract_version": .string("1.2.0"), "aria_supported_version": .string("v2"),
            "capability_digest": .string("7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06"),
        ])
        for name in ["moot_review_fact", "moot_connection_proposals"] {
            let arguments: JSONValue = name == "moot_review_fact"
                ? .object(["fact_id": .string("11111111-2222-3333-4444-555555555555"), "decision": .string("accept")])
                : .object([:])
            let outcomes = try await runBothPaths(name: name, arguments: arguments, compatibility: compatibility)
            #expect(outcomes.daemon == outcomes.entry)
            let error = try #require(outcomes.entry.refusal)
            #expect(error.code == -32602)
            #expect(error.message == "\(name) requires FirstPartyProvider 1.3.0")
            #expect(outcomes.daemonCalls.isEmpty)
            #expect(outcomes.entryCalls.isEmpty)
        }
    }
}
