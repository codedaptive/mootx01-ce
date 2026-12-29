// EstateAdminPayload.swift
//
// Codable wire shape for the moot-mgr ADMIN PLANE, reached only through the gated
// control surface (HTTPReadAPI.applyControl). Metadata only; no rung/memory content.

import Foundation
import GeniusLocusKit

/// The admin section of `GET /api/estates`: local provisioned estates unioned
/// with the daemon's hosted estates, distinct from the event-derived rollups.
/// An available section can be empty; both sources absent yields no section.
public struct EstateAdminPayload: Codable, Sendable, Equatable {
    /// Admin-hosted estates in source order. `EstateAdmin.payload()` sorts its
    /// local rows by UUID; the route keeps local order, then daemon-only rows.
    public let hosted: [EstateAdminEntry]

    /// Create an admin section with rows in the supplied order.
    public init(hosted: [EstateAdminEntry]) {
        self.hosted = hosted
    }

    /// Union sections by ASCII case-insensitive UUID. Keep local order, replacing
    /// each match with the whole daemon entry (including its UUID text), then append
    /// daemon-only rows in daemon order. A missing source leaves the other unchanged;
    /// both absent yields nil, while an available empty section remains present.
    public static func merged(local: EstateAdminPayload?, daemon: EstateAdminPayload?) -> EstateAdminPayload? {
        guard let local else { return daemon }
        guard let daemon else { return local }

        func uuidKey(_ uuid: String) -> [UInt8] {
            // Local rows are uppercase in both ports; daemon UUID text belongs
            // to the daemon and stays as-is. Fold ASCII A-Z only for matching
            // (lowercase is 32 above uppercase), leaving row text intact.
            uuid.utf8.map { byte in
                (UInt8(ascii: "A")...UInt8(ascii: "Z")).contains(byte) ? byte + 32 : byte
            }
        }

        // On duplicate daemon UUIDs, the first row wins a local match; unmatched
        // daemon rows, duplicates included, are appended in daemon order.
        let daemonByUUID = Dictionary(daemon.hosted.map { (uuidKey($0.estateUUID), $0) }, uniquingKeysWith: { first, _ in first })
        let localUUIDs = Set(local.hosted.map { uuidKey($0.estateUUID) })
        var hosted = local.hosted.map { daemonByUUID[uuidKey($0.estateUUID)] ?? $0 }
        hosted.append(contentsOf: daemon.hosted.filter { !localUUIDs.contains(uuidKey($0.estateUUID)) })
        return EstateAdminPayload(hosted: hosted)
    }
}
