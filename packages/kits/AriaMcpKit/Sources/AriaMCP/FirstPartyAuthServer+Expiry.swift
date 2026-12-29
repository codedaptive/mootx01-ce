// FirstPartyAuthServer+Expiry.swift

extension FirstPartyAuthServer {
    /// Remove challenges past their lifetime. Called before every capacity
    /// judgement so a full table of dead entries never refuses a live peer.
    func expireChallenges(asOf current: UInt64) {
        challenges = challenges.filter { current <= $0.value.expiresAt }
    }

    /// Remove sessions past either deadline, on the same schedule and for the
    /// same reason.
    func expireSessions(asOf current: UInt64) {
        sessions = sessions.filter { current <= $0.value.idleExpiry && current <= $0.value.absoluteExpiry }
    }
}
