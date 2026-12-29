// FirstPartyInProcessProviderTests+Support.swift: the two-path harness, recording provider and fixed authority shared by the suite.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension FirstPartyInProcessProviderTests {

    /// Records every call it receives. It owns four tools (the list tool is
    /// owned so the 1.2.0 list selector can reach admission); any other name is
    /// not its to dispatch, so the caller must refuse it before dispatch.
    actor RecordingProvider: FirstPartyProvider {
        struct Call: Equatable, Sendable {
            let name: String
            let arguments: JSONValue
            let recallPolicy: FirstPartyRecallPolicy
            let estateIdentifier: UUID
        }

        private let owned: Set<String>
        private(set) var calls: [Call] = []

        init(owned: Set<String> = ["moot_file_memory", "moot_memory_get", "moot_memory_list", "moot_recall_precise"]) {
            self.owned = owned
        }

        func isFirstPartyProviderTool(_ name: String) async -> Bool {
            owned.contains(name)
        }

        var firstPartyProviderToolList: [ProjectedTool] {
            get async {
                owned.sorted().map { name in
                    ProjectedTool(
                        name: name,
                        description: "Recording fake for \(name).",
                        inputSchema: .object(["type": .string("object")]),
                        provenance: .product)
                }
            }
        }

        func dispatchFirstPartyProviderTool(
            name: String,
            arguments: JSONValue,
            context: FirstPartyProviderCallContext
        ) async throws -> JSONValue {
            calls.append(Call(
                name: name,
                arguments: arguments,
                recallPolicy: context.recallPolicy,
                estateIdentifier: context.estateIdentifier))
            return .object(["source": .string("recording"), "tool": .string(name)])
        }
    }

    /// A recall authority that returns one fixed policy for every caller.
    struct FixedAuthority: FirstPartyRecallPolicyAuthority {
        let policy: FirstPartyRecallPolicy

        func currentFirstPartyRecallPolicy(
            for caller: FirstPartyProviderCallContext
        ) async -> FirstPartyRecallPolicy {
            policy
        }
    }

    /// The Community lane is not under test. An empty handler keeps the
    /// daemon dispatcher's Community branch from ever matching.
    private struct NoCommunity: CommunityToolHandler {
        func isCommunityTool(_ name: String) -> Bool { false }
        var communityToolList: [ProjectedTool] { [] }

        func dispatch(
            name: String,
            arguments: JSONValue,
            recallPolicy: FirstPartyRecallPolicy
        ) async throws -> JSONValue {
            throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "Method not found: \(name)")
        }
    }

    /// The result of running one call down both paths.
    struct PathOutcomes {
        let daemon: CallOutcome
        let entry: CallOutcome
        let daemonCalls: [RecordingProvider.Call]
        let entryCalls: [RecordingProvider.Call]
        let estateIdentifier: UUID
    }

    /// A fresh in-memory estate, opened the way the existing provider tests
    /// open one (`ServerTests`, `makeKitAndHandle` in `HTTPServerTests+Support.swift:30`).
    func makeEstateSession() async throws -> FirstPartyProviderEstateSession {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "first-party-in-process-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return FirstPartyProviderEstateSession(kit: kit, handle: handle)
    }

    /// The daemon identity for an estate. Only the estate identifier is
    /// observable to the provider, so the other fields are fixed fixtures.
    func makeIdentity(estate: FirstPartyProviderEstateSession) -> FirstPartyServerIdentity {
        FirstPartyServerIdentity(
            name: "ARIA_MCP",
            binaryVersion: "test",
            instanceIdentifier: UUID(),
            estateIdentifier: estate.handle.estateUUID,
            descriptorGeneration: 1,
            credentialGeneration: 1,
            contractRevision: 2,
            mcpProtocolVersion: "2025-11-25")
    }

    /// An authenticated request from an owner session (not restricted to
    /// exportable recall), so the minted context carries the no-grant policy.
    func makeOwnerRequest() -> FirstPartyAuthenticatedRequest {
        FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
            sequence: 1,
            body: Data(),
            restrictsRecallToExportable: false)
    }

    /// The 1.0 tuple, exactly as the legacy admission path reads it.
    var legacyCompatibility: JSONValue {
        .object([
            "contract_version": .string(FirstPartyProviderCatalog.legacyContractVersion),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string(FirstPartyProviderCatalog.legacyCapabilityDigest),
        ])
    }

    /// The 1.1.0 tuple, exactly as the admission path reads it: the prior
    /// version paired with its own digest (the catalog digest before the
    /// 1.2.0 list selector).
    var priorCompatibility: JSONValue {
        .object([
            "contract_version": .string(FirstPartyProviderCatalog.priorContractVersion),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string(FirstPartyProviderCatalog.priorCapabilityDigest),
        ])
    }

    /// The refusal for a missing or mismatched stable compatibility record.
    var stableRefusal: JSONRPCError {
        JSONRPCError(
            code: JSONRPCErrorCode.invalidParams,
            message: "stable FirstPartyProvider calls require a matching first_party_provider compatibility record")
    }

    var captureArguments: JSONValue {
        .object([
            "content": .string("in-process capture"),
            "subject": .string("in-process"),
            "location": .string("test"),
        ])
    }

    /// The daemon path. Mirrors `HTTPServer.firstPartyDispatch`: the dispatcher
    /// is made verified for one authenticated request, then receives one
    /// `tools/call` through `handle(_:)`. A nil `compatibility` omits the
    /// `first_party_provider` key entirely.
    private func daemonOutcome(
        estate: FirstPartyProviderEstateSession,
        provider: any FirstPartyProvider,
        authority: any FirstPartyRecallPolicyAuthority,
        name: String,
        arguments: JSONValue,
        compatibility: JSONValue?
    ) async throws -> CallOutcome {
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "1.1.0"),
            communityHandler: NoCommunity(),
            firstPartyProvider: provider,
            firstPartyRecallPolicyAuthority: authority
        ).withVerifiedFirstPartyRequest(makeOwnerRequest(), identity: makeIdentity(estate: estate))

        var params: [String: JSONValue] = ["name": .string(name), "arguments": arguments]
        if let compatibility {
            params["first_party_provider"] = compatibility
        }
        let response = try #require(await lane.handle(JSONRPCRequest(
            id: .integer(1),
            method: "tools/call",
            params: .object(params))))
        switch response.payload {
        case .result(let value):
            return .dispatched(value)
        case .error(let error):
            return .refused(error)
        }
    }

    /// The in-process entry. Its errors are the `JSONRPCError`s the daemon
    /// path would have turned into a response payload.
    func entryOutcome(
        _ provider: FirstPartyInProcessProvider,
        name: String,
        arguments: JSONValue,
        compatibility: JSONValue?
    ) async throws -> CallOutcome {
        do {
            let value = try await provider.callTool(
                name: name, arguments: arguments, compatibility: compatibility)
            return .dispatched(value)
        } catch let error as JSONRPCError {
            return .refused(error)
        }
    }

    /// Run one call down both paths, each with its own recording provider and
    /// the same authority, and return both outcomes with what each provider saw.
    func runBothPaths(
        name: String,
        arguments: JSONValue,
        compatibility: JSONValue?,
        authority: any FirstPartyRecallPolicyAuthority = FirstPartyNoGrantRecallPolicyAuthority()
    ) async throws -> PathOutcomes {
        let estate = try await makeEstateSession()
        let owned: Set<String> = ["moot_file_memory", "moot_memory_get", "moot_memory_list", "moot_recall_precise",
                                  "moot_review_fact", "moot_connection_proposals", "moot_fact_search"]
        let daemonProvider = RecordingProvider(owned: owned)
        let entryProvider = RecordingProvider(owned: owned)

        let daemon = try await daemonOutcome(
            estate: estate, provider: daemonProvider, authority: authority,
            name: name, arguments: arguments, compatibility: compatibility)

        let entry = await FirstPartyInProcessProvider(
            estateSession: estate, provider: entryProvider, recallPolicyAuthority: authority)
        let direct = try await entryOutcome(
            entry, name: name, arguments: arguments, compatibility: compatibility)

        return PathOutcomes(
            daemon: daemon,
            entry: direct,
            daemonCalls: await daemonProvider.calls,
            entryCalls: await entryProvider.calls,
            estateIdentifier: estate.handle.estateUUID)
    }
}
