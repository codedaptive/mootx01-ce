// mapStatusToError.swift — ConvergenceKitFederation
//
// HostedRelay's HTTP status → SyncError mapping, used by register and send, with the
// error body it decodes.

import Foundation
import ConvergenceKit

// MARK: - Wire types (private to the status mapping)

/// Error body returned for 4xx/5xx responses.
private struct RelayErrorBody: Decodable {
    let error: String
    let detail: String?
}

// MARK: - HTTP status → SyncError mapping (spec §4)

/// Map an HTTP status code from the relay server to the appropriate `SyncError`.
///
/// - 401, 403 → `authenticationFailed`
/// - 404      → `peerUnreachable` (recipient not registered)
/// - 409      → nil (duplicate envelope; treat as success per §3.2)
/// - 4xx/5xx  → `transportFailure`
func mapStatusToError(
    _ status: Int,
    body: Data,
    recipientIdentity: String
) -> SyncError? {
    switch status {
    case 200, 202:
        return nil  // success
    case 409:
        return nil  // duplicate envelope — at-most-once dedup; treat as 202 (§3.2)
    case 401, 403:
        let detail = (try? JSONDecoder().decode(RelayErrorBody.self, from: body))?.detail
            ?? "HTTP \(status)"
        return .authenticationFailed(detail: detail)
    case 404:
        return .peerUnreachable(identity: recipientIdentity)
    default:
        let detail = (try? JSONDecoder().decode(RelayErrorBody.self, from: body))?.detail
            ?? "HTTP \(status)"
        return .transportFailure(detail: detail)
    }
}
