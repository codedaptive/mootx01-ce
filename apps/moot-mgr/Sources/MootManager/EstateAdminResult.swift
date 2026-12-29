// EstateAdminResult.swift
//
// Codable wire shape for the moot-mgr ADMIN PLANE, reached only through the gated
// control surface (HTTPReadAPI.applyControl). Metadata only; no rung/memory content.

import Foundation
import GeniusLocusKit

// MARK: - EstateAdminResult (verb response)

/// The result of an admin verb. Carries the gate-style `ok`/`detail` plus, on a
/// successful provision, the new estate's identity so the wizard can show it and
/// the management view can pick it up.
public struct EstateAdminResult: Codable, Sendable, Equatable {
    /// Whether the verb succeeded.
    public let ok: Bool
    /// Human-readable detail ("provisioned GLK estate …", "quiesced", an error).
    public let detail: String
    /// The affected estate's UUID (string), when known. nil on a request that
    /// failed before an estate could be identified (e.g. a malformed body).
    public let estateUUID: String?
    /// The affected estate's current mount state after the verb, when known.
    public let mountState: String?

    public init(ok: Bool, detail: String, estateUUID: String? = nil, mountState: String? = nil) {
        self.ok = ok
        self.detail = detail
        self.estateUUID = estateUUID
        self.mountState = mountState
    }
}
