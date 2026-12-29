// MootManager+LatticePayload.swift
//
// The `GET /api/lattice` payload builder.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - Lattice snapshot (GET /api/lattice)

    /// Build the `GET /api/lattice` payload: active lattice addresses with
    /// drawer counts, proxied from ARIA_MCP and annotated with FDC labels.
    ///
    /// Proxies ARIA_MCP's `GET /api/lattice` endpoint (which groups non-tombstoned
    /// drawers by their `udcCode` and returns code + count pairs). On any
    /// failure — daemon unreachable, non-200 (including 3xx), body reaching
    /// the 10 MiB cap, decode error, timeout — returns `pending: true` with an empty
    /// address list. Both ports count only body bytes toward the cap.
    /// Labels are resolved from the bundled `FDCFrame` via
    /// `FDC.label(for:)` without touching the estate; nil label means the
    /// code is MDCC or otherwise not in the current FDC frame.
    ///
    /// CONTENT-SAFETY INVARIANT: only classification codes, FDC heading labels
    /// (from the bundled taxonomy, not from estate content), and integer counts
    /// cross this surface.
    public func latticePayload() async -> LatticeSnapshotPayload {
        // The ARIA_MCP raw proxy response shape (code + count only, no labels).
        struct ARIALatticeAddress: Decodable { let code: String; let count: Int }
        struct ARIALatticePayload: Decodable { let addresses: [ARIALatticeAddress] }

        guard let url = URL(string: daemonBase + "/api/lattice") else {
            return LatticeSnapshotPayload(addresses: [], pending: true)
        }
        do {
            let data = try await Self.fetchARIAData(from: url)
            let proxy = try JSONDecoder().decode(ARIALatticePayload.self, from: data)
            let addresses = proxy.addresses.compactMap { entry -> LatticeAddressPayload? in
                guard !entry.code.isEmpty, entry.code != "000" else { return nil }
                return LatticeAddressPayload(
                    code: entry.code,
                    label: fdc.label(for: entry.code),
                    count: entry.count
                )
            }
            return LatticeSnapshotPayload(addresses: addresses, pending: false)
        } catch {
            logger.debug("ARIA_MCP lattice proxy unavailable: \(String(describing: error))")
            return LatticeSnapshotPayload(addresses: [], pending: true)
        }
    }
}
