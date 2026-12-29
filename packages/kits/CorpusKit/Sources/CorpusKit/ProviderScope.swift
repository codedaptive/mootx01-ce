// ProviderScope.swift
//
// The estate, wing or room a provider is scoped to, with its keyed Codable form.

import Foundation

public enum ProviderScope: Codable, Sendable, Equatable, Hashable {
    case estate
    case wing(String)
    case room(String)
    private enum CodingKeys: String, CodingKey { case kind, nodeID = "nodeId" }
    public init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        switch try container.decode(ProviderScopeKind.self, forKey: .kind) {
        case .estate: self = .estate
        case .wing: self = .wing(try container.decode(String.self, forKey: .nodeID))
        case .room: self = .room(try container.decode(String.self, forKey: .nodeID))
        }
    }
    public func encode(to encoder: any Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        switch self {
        case .estate: try container.encode(ProviderScopeKind.estate, forKey: .kind)
        case .wing(let id):
            try container.encode(ProviderScopeKind.wing, forKey: .kind)
            try container.encode(id, forKey: .nodeID)
        case .room(let id):
            try container.encode(ProviderScopeKind.room, forKey: .kind)
            try container.encode(id, forKey: .nodeID)
        }
    }
}
