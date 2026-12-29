// AriaSurfaceV2Tests+Fakes.swift: the monitoring control, handler spies and provider spy the selected-surface tests drive.
import Foundation
import CognitionKit
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import AriaMCP

actor V2RecordingMonitoringControl: MonitoringControl {
    private var enabled: Bool?
    private var reads = 0
    private var writes = 0

    init(enabled: Bool?) {
        self.enabled = enabled
    }

    func read() async -> Bool? {
        reads += 1
        return enabled
    }

    func set(_ enabled: Bool) async {
        writes += 1
        self.enabled = enabled
    }

    func counts() -> (reads: Int, writes: Int) {
        (reads, writes)
    }
}

final class V2CommunityHandlerInvocationLog: @unchecked Sendable {
    var toolListReads = 0
    var routeChecks = 0
    var dispatches = 0
    /// The caller unlock each community dispatch received, in call order.
    var policies: [FirstPartyRecallPolicy] = []
}

struct V2CommunityHandlerSpy: CommunityToolHandler {
    let log: V2CommunityHandlerInvocationLog

    func isCommunityTool(_ name: String) -> Bool {
        log.routeChecks += 1
        return name == "moot_community_test"
    }

    var communityToolList: [ProjectedTool] {
        log.toolListReads += 1
        return [ProjectedTool(
            name: "moot_community_test",
            description: "Community test tool.",
            inputSchema: .object(["type": .string("object")]),
            provenance: .community)]
    }

    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        log.dispatches += 1
        log.policies.append(recallPolicy)
        return .object(["source": .string("community")])
    }
}

actor V2FirstPartyHandlerSpy: FirstPartyToolHandler {
    private var toolListReads = 0
    private var routeChecks = 0
    private var dispatches = 0

    func isFirstPartyTool(_ name: String) async -> Bool {
        routeChecks += 1
        return true
    }

    var firstPartyToolList: [ProjectedTool] {
        get async {
            toolListReads += 1
            return [ProjectedTool(
                name: "first_party.test",
                description: "First-party test tool.",
                inputSchema: .object(["type": .string("object")]),
                provenance: .product)]
        }
    }

    func dispatch(name: String, arguments: JSONValue) async throws -> JSONValue {
        dispatches += 1
        return .object(["source": .string("first-party")])
    }

    func invocationCounts() -> (toolListReads: Int, routeChecks: Int, dispatches: Int) {
        (toolListReads, routeChecks, dispatches)
    }
}

actor V2StableProviderSpy: FirstPartyProvider {
    private var calls: [String] = []

    func isFirstPartyProviderTool(_ name: String) async -> Bool {
        FirstPartyProviderCatalog.registry.operation(named: name) != nil
    }

    var firstPartyProviderToolList: [ProjectedTool] {
        get async { FirstPartyProviderCatalog.projectedTools }
    }

    func dispatchFirstPartyProviderTool(
        name: String,
        arguments: JSONValue,
        context: FirstPartyProviderCallContext
    ) async throws -> JSONValue {
        _ = (arguments, context)
        calls.append(name)
        return .object(["implementation": .string("v2-provider")])
    }

    func calledTools() -> [String] { calls }
}
