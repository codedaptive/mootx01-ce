// ManagerLaneRouter+Responses.swift
//
// The router's JSON answers: the error body, the 200 object, and the HTTP answer for each
// gate refusal.

import AriaMCP
import Foundation
import LoopbackHTTP
import ServingLib

extension ManagerLaneRouter {
    /// The operation's answer, or the answer for the error it throws.
    static func answer(_ operation: () async throws -> HTTPResponse) async -> HTTPResponse {
        do {
            return try await operation()
        } catch {
            return response(for: error)
        }
    }

    /// A 200 JSON object, or 503 `unavailable` when it cannot be encoded.
    static func ok(_ fields: [String: JSONValue]) -> HTTPResponse {
        guard let body = try? JSONValue.object(fields).encoded() else { return error(503, "unavailable") }
        return HTTPResponse.json(status: 200, body: body)
    }

    /// The answer for a gate refusal. Any other error (the verifier store failing to
    /// load or save) answers 503 `unavailable`.
    static func response(for error: any Error) -> HTTPResponse {
        switch error as? ManagerLaneRefusal {
        case .exchangeMalformed: return Self.error(400, "bad_request")
        case .passwordNotSet: return Self.error(401, "password_not_set")
        case .exchangeInvalid: return Self.error(401, "exchange_invalid")
        case .proofWrong: return Self.error(401, "unauthorized")
        case .tokenMissing: return Self.error(401, "token_required")
        case .tokenInvalid: return Self.error(401, "token_invalid")
        case .noSetupWindow, .setupCodeWrong: return Self.error(403, "setup_refused")
        case .verifierMalformed: return Self.error(400, "bad_verifier")
        case .throttled(let seconds):
            var response = Self.error(429, "throttled")
            response.headers["Retry-After"] = String(seconds)
            return response
        case .unavailable, nil: return Self.error(503, "unavailable")
        }
    }

    static func error(_ status: Int, _ code: String) -> HTTPResponse {
        HTTPResponse.json(status: status, body: Data(#"{"error":"\#(code)"}"#.utf8))
    }
}
