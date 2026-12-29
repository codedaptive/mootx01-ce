import AriaMCPWire
import ServingLib

/// Connection search, map and proposals as v2 envelopes.
extension AriaV2KnowledgeJournalService {
    public func connectionSearch(_ request: AriaV2ConnectionSearchRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.connectionSearch, context: context) { return Self.refusal(.connectionSearch, refusal) }
        let edges = try await backend.connectionSearch(request, context: context)
        return Self.success(.connectionSearch, effect: .read, data: .object(["edges": .array(edges.map(Self.tunnel))]), text: "Found \(edges.count) authorized connections.")
    }

    public func connectionMap(_ request: AriaV2ConnectionMapRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.connectionMap, context: context) { return Self.refusal(.connectionMap, refusal) }
        let edges = try await backend.connectionMap(request, context: context)
        return Self.success(.connectionMap, effect: .read, data: .object(["edges": .array(edges.map(Self.tunnel))]), text: "Mapped \(edges.count) authorized connections.")
    }

    public func connectionProposals(_ request: AriaV2ConnectionProposalsRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.connectionProposals, context: context) { return Self.refusal(.connectionProposals, refusal) }
        let edges = try await backend.connectionProposals(request, context: context)
        return Self.success(.connectionProposals, effect: .read, data: .object(["edges": .array(edges.map(Self.tunnel))]), text: "Found \(edges.count) proposed connections.")
    }
}
