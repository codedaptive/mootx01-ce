/// Installer operations, injected. The installer-parity artifacts (daemon
/// bundle, disabled LaunchAgent) live in MootInstallerCore; a production
/// conformer of THIS handover seam is composed only when live handover is
/// authorized. Tests inject counting fakes.
public protocol InstallerAuthority: Sendable {
    /// Handover step 1: install the target, disabled.
    func prepareTargetDisabled() async throws
    /// Handover step 7: remove the source — legal ONLY after target readiness.
    func removeSource() async throws
    /// Handover step 8a: restore the still-installed source configuration.
    func rollbackToSource() async throws
}
