// EstateAdminRequest.swift
//
// Codable wire shape (the provisioning request) for the moot-mgr ADMIN PLANE.
//
// ========================== ADMIN = PRIVILEGED WRITES =======================
// The admin plane PROVISIONS estates and drives their lifecycle (quiesce, drain)
// — it creates real MOOTs through the GLK substrate. These are the most
// privileged operations the resident host performs. moot-mgr does not remove
// estates (R-13 (MOOT_MGR_SPEC §16, Estate removal)); see BUG-16 (docs/reference/MOOT_MGR_INTERFACE.md).
// EVERY admin verb is reached ONLY through the gated control surface
// (HTTPReadAPI.applyControl), which both the UDS channel (0600, owner-only) and
// the HTTP control path dispatch through. The HTTP path passes the request gate
// (Host, Origin, body size) and then the constant-time Bearer token check before
// it reaches `applyControl`. The unauthenticated read surface never runs an admin
// verb: GET /api/estates reads `EstateAdmin.payload()`, which returns metadata only.
//
// The request bodies (this file and EstateLifecycleRequest.swift) are the JSON a
// privileged client sends after the gate has admitted it; the result/payload shapes
// (EstateAdminResult, EstateAdminPayload, EstateAdminEntry) are what flows back. Like the
// read payloads, everything here is metadata only (names, kinds, enums, counts,
// ISO-8601 timestamps) — no rung/memory content ever crosses an admin response.
// ===========================================================================

import Foundation
import GeniusLocusKit

// MARK: - EstateAdminRequest (POST /api/control/estate/provision)

/// The provisioning request an admin client sends to create a new estate.
///
/// Collected by the provisioning wizard and sent as the JSON body of
/// the gated `/api/control/estate/provision` verb. The fields mirror `EstateProvisionParams`
/// (the GLK creation params) plus the backend choice and the owner identifier the host stamps
/// on the new MOOT's manifest. Rule: MOOT_MGR_SPEC §16, Provision.
///
/// The admin engine validates these before touching storage; an invalid request
/// (empty name, low > high zoom, unknown kind) is rejected with `ok:false` and
/// never provisions a partial estate.
public struct EstateAdminRequest: Codable, Sendable, Equatable {
    /// Human-readable estate name (non-empty). Written to the manifest.
    public let estateName: String
    /// Composition kind: "GLK" | "CorpusOnly" | "LocusOnly" (EstateKind raw value).
    public let kind: String
    /// Storage backend: "InMemory" | "SQLite" (EstateBackendKind raw value).
    public let backend: String
    /// Zoom-window lower bound (UDC lattice). Must be <= zoomWindowHigh.
    public let zoomWindowLow: Int
    /// Zoom-window upper bound.
    public let zoomWindowHigh: Int
    /// Framework profile name (unqualified; GLK adds the kind prefix on write).
    public let frameworkProfile: String
    /// Sync mode: "None" | "CloudKit" | "Federation" (SyncMode raw value).
    public let syncMode: String
    /// Owner identifier stamped on the new estate's manifest (non-empty).
    public let owner: String

    public init(
        estateName: String,
        kind: String,
        backend: String,
        zoomWindowLow: Int,
        zoomWindowHigh: Int,
        frameworkProfile: String,
        syncMode: String,
        owner: String
    ) {
        self.estateName = estateName
        self.kind = kind
        self.backend = backend
        self.zoomWindowLow = zoomWindowLow
        self.zoomWindowHigh = zoomWindowHigh
        self.frameworkProfile = frameworkProfile
        self.syncMode = syncMode
        self.owner = owner
    }
}
