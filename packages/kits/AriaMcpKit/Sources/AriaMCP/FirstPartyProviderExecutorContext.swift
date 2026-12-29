// FirstPartyProviderExecutorContext.swift

/// Resolves the estate session for a stable first-party provider. The
/// provider owns its own long-lived executor, including session and ledger
/// state. In the daemon, this context supplies the current session when that
/// executor needs to refresh after a close/reopen.
/// `FirstPartyInProcessProvider` installs a context that always returns the
/// session its owner passed in, for the life of the instance.
public protocol FirstPartyProviderExecutorContext: Sendable {
    func currentEstateSession() async throws -> FirstPartyProviderEstateSession
}
