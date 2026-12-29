// HTTPServer+GraphSnapshot.swift

import Foundation
import LoopbackHTTP

extension HTTPServer {
    // MARK: - GET /api/graph

    /// Serve the pre-computed topology snapshot from the stats store.
    ///
    /// The autonomic governor recomputes topology on its own cadence
    /// (default 5 min) and writes the payload to ObserverSink via the
    /// `topologyHandler` closure injected at AutonomicGovernor init.
    /// AriaResident wires the matching `topologyReader` closure here.
    ///
    /// When `topologyReader` is nil (no store configured) or returns nil (no
    /// snapshot written yet), responds with `structurePending: true`. There is
    /// NO compute-on-read fallback — this is intentional: the governor is the
    /// single source of topology truth.
    ///
    /// Always reads the **default estate's** topology snapshot by passing `nil`
    /// to the reader. The `?estate=` query param from GET /api/graph is
    /// intentionally NOT forwarded here — an unauthenticated caller must not
    /// be able to select an arbitrary registered estate's snapshot.
    ///
    /// Content-safety: the payload bytes come from the governor directly and
    /// contain only UUIDs, ordinals, floats, and ISO-8601 timestamps.
    static func graphSnapshot(topologyReader: (@Sendable (String?) async -> Data?)?) async -> HTTPResponse {
        let pending = Data(#"{"nodes":[],"edges":[],"structurePending":true,"communities":[]}"#.utf8)
        guard let reader = topologyReader else {
            return HTTPResponse(status: 200, headers: ["Content-Type": "application/json"], body: pending)
        }
        // Pass nil so the reader uses the default estate. See doc comment above
        // for why a caller-supplied estate string is never accepted here.
        guard let body = await reader(nil) else {
            return HTTPResponse(status: 200, headers: ["Content-Type": "application/json"], body: pending)
        }
        return HTTPResponse(status: 200, headers: ["Content-Type": "application/json"], body: body)
    }
}
