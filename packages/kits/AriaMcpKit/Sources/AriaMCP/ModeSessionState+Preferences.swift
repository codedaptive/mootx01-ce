import Foundation

extension ModeSessionState {
    // MARK: - Test seam

    /// Override the coaching cadence. Used by tests to trigger coaching quickly
    /// without going through the estate setting. Sets `configuredFromEstate = true`
    /// so that `ToolDispatcher.dispatch` skips the provisioned-config read on the
    /// first tool call — the seam takes full precedence over the estate key.
    func setCoachingCallsX(_ value: Int) {
        coachingCallsX = value
        configuredFromEstate = true
    }

    // MARK: - Estate provisioned preferences

    /// Apply preferences read from the estate's `modes_config` setting (via
    /// `GeniusLocusKit.provisionedModesConfig(for:)`).
    ///
    /// Called by `ToolDispatcher.dispatch` on the first tool call of the session.
    /// Subsequent calls are no-ops (guarded by `configuredFromEstate`).
    ///
    /// - Parameters:
    ///   - stickyEnabled: from `ModesManifest.stickyEnabled`. `false` makes all
    ///     mode declarations advisory-only (no sticky state recorded).
    ///   - coachingCalls: from `ModesManifest.coachingCalls`. `0` suppresses all
    ///     coaching blocks. Replaces the spec-default `coachingCallsX = 25`.
    func applyPreferences(stickyEnabled: Bool, coachingCalls: Int) {
        guard !configuredFromEstate else { return }
        self.stickyEnabled = stickyEnabled
        self.coachingCallsX = coachingCalls
        configuredFromEstate = true
    }
}
