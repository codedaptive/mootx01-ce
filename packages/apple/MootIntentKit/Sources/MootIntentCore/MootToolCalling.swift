import ServingLib

// MARK: - MootToolCalling
//
// The sole seam between MootIntentKit and the substrate. Every caller (the URL
// router, the share sink, any host surface built on this core) calls through
// this protocol. The sources import neither GeniusLocusKit nor PersistenceKit;
// LocusKit is imported for `defaultWingName` in
// MootToolCalling+StructuredRecall.swift.
//
// The host's concrete type conforms to this protocol. Hosts and test suites
// provide conformances; this package ships none.
//
// `actor` isolation: callers may drive `callTool` from any isolation domain,
// including @MainActor; the protocol is Sendable-safe because conformances
// must be actors, which serialize calls.

/// The seam MootIntentKit uses to reach the MOOT. Conforming types live
/// above this package (the host's bridge) or in test infrastructure. The kit
/// never imports the concrete type.
public protocol MootToolCalling: Actor, Sendable {
    /// Invoke a named moot_* tool with string/bool/integer arguments and
    /// return the result. Arguments are JSONValue so callers can pass
    /// typed values (string, bool) without reaching into the substrate's
    /// own parameter structs.
    ///
    /// A conformance reports a call that got no answer as an error result with
    /// `failureOrigin` `.transport` (see `IntentCallResult.transportFailure(_:)`),
    /// and a call it could not send at all with `failureOrigin` `.notSent` (see
    /// `IntentCallResult.notSent(_:)`).
    /// An error result with the default origin is read as a substrate refusal.
    func callTool(_ name: String, arguments: [String: JSONValue]) async -> IntentCallResult
}
