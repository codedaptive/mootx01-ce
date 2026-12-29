// UnixListenStep.swift
//
// The observation points `POSIXSocket.listenUnix(path:onStep:)` reports.

/// Synchronous observation points while a Unix-domain listener is created.
public enum UnixListenStep: Sendable, Equatable {
    /// Bind succeeded; the library's chmod to 0600 has not run yet.
    case bound
    /// The library's chmod to 0600 succeeded; listen has not run yet.
    case ownerOnly
    /// Listen succeeded; the listening descriptor has not been returned yet.
    case listening
}
