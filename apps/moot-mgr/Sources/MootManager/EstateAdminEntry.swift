// EstateAdminEntry.swift
//
// Codable wire shape for the moot-mgr ADMIN PLANE, reached only through the gated
// control surface (HTTPReadAPI.applyControl). Metadata only; no rung/memory content.

import Foundation
import GeniusLocusKit

// MARK: - EstateAdminEntry / EstateAdminPayload (admin read reflection)

/// One local or daemon-hosted estate as reflected into the read plane: identity,
/// kind, backend, mount state, and optional duty state. The Estates view
/// (MOOT_MGR SPEC §13) renders these as badges. Metadata only.
public struct EstateAdminEntry: Codable, Sendable, Equatable {
    /// Estate UUID (string).
    public let estateUUID: String
    /// Display name from the manifest.
    public let estateName: String
    /// Composition kind raw value ("GLK" | "CorpusOnly" | "LocusOnly").
    public let kind: String
    /// Backend raw value ("InMemory" | "SQLite" | "PostgreSQL" | "closed").
    /// InMemory is flagged volatile by the renderer.
    public let backend: String
    /// Current mount-state raw value ("mounted" | "quiesced" | "draining" |
    /// "unmounted" | "closed").
    public let mountState: String
    /// Duty state of the EstateHost serving the estate, as the daemon reports it
    /// ("notStarted" | "starting" | "running" | "stopped" | "unhosted"); nil when the
    /// row comes only from the local EstateAdmin or from a daemon that omits it.
    public let dutyState: String?

    /// Create a metadata row, passing through daemon state values unchanged.
    public init(estateUUID: String, estateName: String, kind: String, backend: String, mountState: String, dutyState: String? = nil) {
        self.estateUUID = estateUUID
        self.estateName = estateName
        self.kind = kind
        self.backend = backend
        self.mountState = mountState
        self.dutyState = dutyState
    }
}
