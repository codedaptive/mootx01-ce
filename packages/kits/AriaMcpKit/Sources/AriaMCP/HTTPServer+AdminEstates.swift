// HTTPServer+AdminEstates.swift

import Foundation
import GeniusLocusKit
import LoopbackHTTP

extension HTTPServer {
    // MARK: - GET /api/admin/estates

    /// List the estates a serve holds, for the admin page: 200 and
    /// `{"hosted":[entry...]}`, one entry per estate, each with exactly
    /// `estateUUID`, `estateName`, `kind`, `backend`, `mountState` and `dutyState`.
    /// If the payload fails to encode, one stderr line says so and the body is
    /// `{"hosted":[]}`.
    ///
    /// GET /api/admin/estates serves exactly this snapshot for the dispatcher's
    /// tooling. The rows come from `adminEstateEntries`, the same builder
    /// `hostedEstatesListing` renders, so the two listings cannot drift apart. The
    /// body's object keys are sorted and `/` is unescaped. The builder takes no transport,
    /// request or authentication.
    public static func adminEstatesSnapshot(
        kit: GeniusLocusKit,
        defaultEstate: EstateHandle,
        registeredEstates: [EstateHandle],
        estateHosts: [EstateHostStatus]
    ) async -> AriaReadSnapshot {
        let entries = await adminEstateEntries(
            kit: kit,
            defaultHandle: defaultEstate,
            registered: registeredEstates,
            estateHosts: estateHosts
        )
        let payload = ARIAAdminEstatesPayload(hosted: entries)
        do {
            // Sorted keys, `/` unescaped (SortedJSON), the same byte-stable body as `latticeSnapshot`.
            return AriaReadSnapshot(status: 200, body: try SortedJSON.encode(payload))
        } catch {
            Logging.stderr.log("GET /api/admin/estates encode failed: \(error)")
            return AriaReadSnapshot(status: 200, body: Data(#"{"hosted":[]}"#.utf8))
        }
    }

    /// GET /api/admin/estates: 404 `{"error":"not_found"}` when the dispatcher has
    /// no tooling (community-only mode), else `adminEstatesSnapshot` for its
    /// default and registered estates and this serve's hosts.
    static func adminEstatesRoute(
        dispatcher: ARIA_MCPDispatcher,
        estateHosts: [EstateHostStatus]
    ) async -> HTTPResponse {
        guard let tooling = dispatcher.tooling else { return notFoundJSON() }
        return jsonResponse(await adminEstatesSnapshot(
            kit: tooling.kit,
            defaultEstate: tooling.handle,
            registeredEstates: tooling.registeredEstates,
            estateHosts: estateHosts
        ))
    }
}
