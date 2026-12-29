// ScopedModelID.swift
//
// A model identity under a provider scope, and its raw form (`model`, or `model/<nodeID>` under a wing or room).

import Foundation

public struct ScopedModelID: Codable, Sendable, Equatable, Hashable {
    public let model: String
    public let scope: ProviderScope
    public init(model: String, scope: ProviderScope) { self.model = model; self.scope = scope }
    public var rawValue: String {
        switch scope {
        case .estate: model
        case .wing(let id), .room(let id): "\(model)/\(id)"
        }
    }
    public static func parse(_ rawValue: String, expectedScope: ProviderScopeKind) throws -> ScopedModelID {
        let pieces = rawValue.split(separator: "/", omittingEmptySubsequences: false)
        guard !pieces.isEmpty, !pieces[0].isEmpty else { throw ScopedModelIDError.invalid(rawValue) }
        switch expectedScope {
        case .estate:
            guard pieces.count == 1 else { throw ScopedModelIDError.invalid(rawValue) }
            return .init(model: String(pieces[0]), scope: .estate)
        case .wing, .room:
            guard pieces.count == 2, UUID(uuidString: String(pieces[1])) != nil else {
                throw ScopedModelIDError.invalid(rawValue)
            }
            let scope: ProviderScope = expectedScope == .wing ? .wing(String(pieces[1])) : .room(String(pieces[1]))
            return .init(model: String(pieces[0]), scope: scope)
        }
    }
}
