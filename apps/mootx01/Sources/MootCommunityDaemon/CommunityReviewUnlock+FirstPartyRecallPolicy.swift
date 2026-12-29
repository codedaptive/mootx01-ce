// CommunityReviewUnlock+FirstPartyRecallPolicy.swift
// The review unlock built from a verified first-party recall policy.

import AriaMCP
import Foundation

// MARK: - Caller unlock

extension CommunityReviewUnlock {
    /// The review unlock carried by a verified first-party recall policy: its
    /// maximum sensitivity, and exportable-only when the policy is.
    init(_ policy: FirstPartyRecallPolicy) {
        self.init(maximumSensitivity: policy.maximumSensitivity,
                  exportableOnly: policy.exportability == .exportableOnly)
    }
}
