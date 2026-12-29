// HTTPReadAPI+AdminControl.swift
//
// Admin verbs dispatched to the `EstateAdmin` engine, and their refusal details.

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
    /// Dispatch an admin verb to the `EstateAdmin` engine. Reached only from
    /// `applyControl` — and therefore only AFTER the gate (the request gate and
    /// Bearer token over HTTP, or 0600 UDS). A host with no admin engine wired
    /// reports the verb as unavailable rather than 404, so the gate boundary is
    /// unchanged.
    func applyAdminControl(path: String, body: Data) async -> ControlResponse {
        guard let admin else {
            return .of(EstateAdminResult(ok: false, detail: "admin plane not available on this host"))
        }
        // Read the host's injected clock once and pass the instant in; the engine
        // floors it to whole seconds.
        let now = clock()
        let decoder = JSONDecoder()
        do {
            switch path {
            case "/api/control/estate/provision":
                let req = try decoder.decode(EstateAdminRequest.self, from: body)
                return .of(try await admin.provision(req, now: now))
            case "/api/control/estate/quiesce":
                let req = try decoder.decode(EstateLifecycleRequest.self, from: body)
                return .of(try await admin.quiesce(req))
            case "/api/control/estate/drain":
                let req = try decoder.decode(EstateLifecycleRequest.self, from: body)
                return .of(try await admin.drain(req))
            default:
                return .of(EstateAdminResult(ok: false, detail: "unknown admin verb"))
            }
        } catch let error as AdminError {
            // Map the engine's structured validation/guard errors to a refusal
            // result (ok:false) — these are caller errors, not host faults.
            return .of(EstateAdminResult(ok: false, detail: Self.adminErrorDetail(error)))
        } catch let error as DecodingError {
            return .of(EstateAdminResult(ok: false, detail: "malformed admin request body: \(Self.decodingDetail(error))"))
        } catch {
            // GLK / storage failure — a host-side fault. Report ok:false with the
            // reason as `estate operation failed: <reason>` (MOOT_MGR_INTERFACE §4, AdminError).
            logger.error("admin verb \(path, privacy: .public) failed: \(String(describing: error))")
            return .of(EstateAdminResult(ok: false, detail: Self.engineFailureDetail(error)))
        }
    }

    /// Human-readable detail for an `AdminError`, surfaced in the verb result.
    static func adminErrorDetail(_ error: AdminError) -> String {
        switch error {
        case let .invalidRequest(detail): return "invalid request: \(detail)"
        case let .unknownEstate(uuid): return "unknown estate '\(uuid)'"
        case let .estateKeyUnavailable(detail):
            return "estate key unavailable: \(detail); no estate was created"
        case let .insideInstallTree(refusal): return refusal.description
        }
    }

    /// A short reason string for a `DecodingError` (which field/shape was wrong).
    static func decodingDetail(_ error: DecodingError) -> String {
        switch error {
        case let .keyNotFound(key, _): return "missing field '\(key.stringValue)'"
        case let .typeMismatch(_, ctx): return ctx.debugDescription
        case let .valueNotFound(_, ctx): return ctx.debugDescription
        case let .dataCorrupted(ctx): return ctx.debugDescription
        @unknown default: return "decoding error"
        }
    }
}
