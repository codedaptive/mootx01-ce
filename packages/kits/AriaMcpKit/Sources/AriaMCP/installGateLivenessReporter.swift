import ServingLib

/// Installs a `GateLivenessMonitor` with the default bound and the real clock
/// on `globalConcurrencyGate`, the gate every `HTTPServer` uses by default, so
/// `reporter` is called once per stall when that gate stays full past the bound.
///
/// `reporter` runs on the accept thread and must not block. Returns the
/// install's result: `true` for the first monitor on that gate, `false` if one
/// was already installed (nothing changes then).
@discardableResult
public func installGateLivenessReporter(
    _ reporter: @escaping @Sendable (GateLivenessFailure) -> Void
) -> Bool {
    globalConcurrencyGate.installLivenessMonitor(GateLivenessMonitor(clock: SystemServingClock(), report: reporter))
}
