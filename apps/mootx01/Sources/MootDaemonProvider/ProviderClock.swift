// MARK: - Injected clocks and randomness

// Determinism: clocks (ProviderClock) and randomness (ProviderRandomness) are
// injected everywhere a security decision is taken. No engine in this module
// ever calls Date or SecRandomCopyBytes directly; the composition roots in
// DaemonShellMain (DaemonShellMain*.swift) are the only license
// (ProductionRandomness.swift holds the one production CSPRNG).

/// Seconds since the Unix epoch, injected.
public typealias ProviderClock = @Sendable () -> UInt64
