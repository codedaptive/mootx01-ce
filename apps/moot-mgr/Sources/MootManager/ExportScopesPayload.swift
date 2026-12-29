// ExportScopesPayload.swift
//
// The body of `GET /api/lane/transfer/export-scopes`: the daemon's
// `ExportScopes`, read from the whole `structuredContent` of
// `moot_community_transfer_export_scopes`. Every scope token it carries
// becomes the export scopes offer.

import Foundation

/// The scopes an export plan may name.
struct ExportScopesPayload: Codable, Equatable, Sendable {
    let scopes: [ExportScopePayload]

    /// Nil unless `state` is a JSON object whose `scopes` is an array of scopes
    /// that each read.
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }
}
