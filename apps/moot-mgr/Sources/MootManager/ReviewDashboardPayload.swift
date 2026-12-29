// ReviewDashboardPayload.swift
//
// The review dashboard (`ReviewDashboard` in the Community contract), read from
// the whole `structuredContent` of `moot_community_review_dashboard`. It is the
// body of `GET /api/lane/review`.

import Foundation

/// Every review mode the daemon reported, each as a `ReviewModePayload`.
struct ReviewDashboardPayload: Codable, Equatable, Sendable {
    let modes: [ReviewModePayload]

    /// Nil unless `state` is a JSON object with a `modes` array whose every
    /// mode reads.
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }
}
