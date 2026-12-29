// HTTPReadAPI+Control.swift
//
// The gated control surface: the Bearer check and the control verb dispatcher.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    // MARK: - Control surface (gated)

    /// Handle a POST /api/control/* request: enforce the Bearer token, then apply
    /// the verb. The Host, Origin and body gate in `serve(_:)` has already run for
    /// this request. See the SECURITY BOUNDARY block at the top of HTTPReadAPI.swift.
    func handleControl(_ request: HTTPRequest) async -> HTTPResponse {
        // 1. Bearer token check (constant-time compare). Runs after the request gate.
        guard isAuthorized(request.bearerToken) else {
            return .json(status: 401, body: Data(#"{"error":"unauthorized"}"#.utf8))
        }
        // 2. Apply the verb.
        let response = await applyControl(path: request.path, body: request.body)
        return .json(status: response.ok ? 200 : 400, body: response.json)
    }

    /// Install or clear the test seam described at `controlDispatchEntryHook`.
    /// Production never calls this, so `applyControl` runs no hook.
    ///
    /// - Parameter hook: The hook to await on each verb entry, or nil to clear it.
    func setControlDispatchEntryHook(_ hook: (@Sendable (String) async -> Void)?) {
        controlDispatchEntryHook = hook
    }

    /// Apply a control verb identified by the request path. Shared by the HTTP
    /// control surface and (via `ControlChannel`) the UDS surface, so both gated
    /// surfaces have identical semantics.
    ///
    /// The monitoring, retention and topology default view verbs return a `ControlResult`.
    /// Admin verbs (estate provision/lifecycle) return a richer
    /// `EstateAdminResult` (estate UUID + mount state). Both are surfaced through
    /// the `ControlResponse` envelope so a single encode path serves both
    /// surfaces; callers read `response.ok` for the status code and encode
    /// `response.json` verbatim.
    ///
    /// Verbs:
    ///   POST /api/control/monitoring/on       → enable monitoring
    ///   POST /api/control/monitoring/off      → disable monitoring
    ///   POST /api/control/retention           → set retention; body {"seconds":N}
    ///   POST /api/control/topology/default-view → set the topology default view; body {"view":"<id>"}
    ///   POST /api/control/estate/provision    → provision a new estate (body: EstateAdminRequest)
    ///   POST /api/control/estate/quiesce      → quiesce  (body: EstateLifecycleRequest)
    ///   POST /api/control/estate/drain        → drain    (body: EstateLifecycleRequest)
    ///   POST /api/control/lane/setup          → set the lane password (body {"code","password"})
    ///   POST /api/control/lane/connect        → connect to the lane (body {"password"})
    ///   POST /api/control/lane/status         → re-prove the held lane credential (no body)
    ///
    /// Any other path, `/api/control/estate/destroy` included, gets the
    /// unknown-verb result: moot-mgr does not remove estates (R-13;
    /// MOOT_MGR_SPEC §16, Estate removal); see BUG-16 (docs/reference/MOOT_MGR_INTERFACE.md).
    func applyControl(path: String, body: Data) async -> ControlResponse {
        // Test seam: a nil hook is one load and no suspension. See controlDispatchEntryHook.
        if let hook = controlDispatchEntryHook { await hook(path) }
        switch path {
        case "/api/control/monitoring/on":
            do { try await manager.setMonitoring(true); return .of(ControlResult(ok: true, detail: "monitoring: ON")) }
            catch { return .of(ControlResult(ok: false, detail: "error")) }
        case "/api/control/monitoring/off":
            do { try await manager.setMonitoring(false); return .of(ControlResult(ok: true, detail: "monitoring: OFF")) }
            catch { return .of(ControlResult(ok: false, detail: "error")) }
        case "/api/control/retention":
            guard
                let obj = try? JSONSerialization.jsonObject(with: body) as? [String: Any],
                let seconds = (obj["seconds"] as? NSNumber)?.intValue,
                seconds > 0
            else { return .of(ControlResult(ok: false, detail: "invalid retention seconds")) }
            do {
                try await manager.setRetention(window: TimeInterval(seconds))
                return .of(ControlResult(ok: true, detail: "retention: \(seconds)s"))
            } catch { return .of(ControlResult(ok: false, detail: "invalid retention seconds")) }
        case "/api/control/topology/default-view":
            return await applyTopologyDefaultView(body: body)
        case "/api/control/estate/provision",
             "/api/control/estate/quiesce",
             "/api/control/estate/drain":
            return await applyAdminControl(path: path, body: body)
        case "/api/control/lane/setup",
             "/api/control/lane/connect",
             "/api/control/lane/status":
            return await Self.applyLaneControl(path: path, body: body, client: laneClient, keepAlive: laneKeepAlive)
        default:
            return .of(ControlResult(ok: false, detail: "unknown control verb"))
        }
    }
}
