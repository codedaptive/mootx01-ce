// EstateBackend+Codable.swift
//
// The catalog file's JSON shape for an `EstateBackend`.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateBackend: Codable {
    private enum CodingKeys: String, CodingKey { case kind, connectionString }

    /// `{"kind": "sqlite"}` or `{"kind": "postgresql", "connectionString": "..."}`.
    /// Spelled out rather than synthesized to produce a stable, portable JSON shape.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let kind = try container.decode(String.self, forKey: .kind)
        let connectionString = try container.decodeIfPresent(String.self, forKey: .connectionString)
        switch (kind, connectionString) {
        case ("sqlite", nil):
            self = .sqlite
        case ("postgresql", let string?) where !string.isEmpty:
            self = .postgresql(connectionString: string)
        case ("sqlite", _?):
            throw DecodingError.dataCorruptedError(
                forKey: .connectionString, in: container,
                debugDescription: "a sqlite backend carries no connectionString")
        case ("postgresql", _):
            throw DecodingError.dataCorruptedError(
                forKey: .connectionString, in: container,
                debugDescription: "a postgresql backend needs a non-empty connectionString")
        default:
            throw DecodingError.dataCorruptedError(
                forKey: .kind, in: container, debugDescription: "unknown backend kind '\(kind)'")
        }
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(kindName, forKey: .kind)
        if case .postgresql(let connectionString) = self {
            try container.encode(connectionString, forKey: .connectionString)
        }
    }
}
