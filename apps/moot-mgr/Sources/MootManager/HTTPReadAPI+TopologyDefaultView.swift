// HTTPReadAPI+TopologyDefaultView.swift: the gated `topology/default-view` control verb.

import Foundation

extension HTTPReadAPI {
    /// Apply `POST /api/control/topology/default-view`, body `{"view":"<id>"}`.
    /// Reached only through `applyControl`, after the gate.
    ///
    /// - Returns: ok with `topology default view: <id>`; a missing, non-string
    ///   or unknown view is refused with `unknown topology view` and stores nothing.
    func applyTopologyDefaultView(body: Data) async -> ControlResponse {
        let refused = ControlResponse.of(ControlResult(ok: false, detail: "unknown topology view"))
        guard let object = try? JSONSerialization.jsonObject(with: body) as? [String: Any],
              let view = object["view"] as? String
        else { return refused }
        do {
            try await manager.setTopologyDefaultView(view)
            return .of(ControlResult(ok: true, detail: "topology default view: \(view)"))
        } catch {
            return refused
        }
    }
}
