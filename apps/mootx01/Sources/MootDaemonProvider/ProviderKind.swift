/// Which provider artifact a claim belongs to.
public enum ProviderKind: String, Sendable, Equatable, CaseIterable {
    /// The Developer-ID direct-install app-like daemon.
    case direct = "direct-install"
    /// The sandboxed nested SMAppService helper.
    case bundled = "bundled-helper"
}
