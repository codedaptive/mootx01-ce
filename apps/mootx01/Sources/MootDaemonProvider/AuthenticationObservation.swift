/// Whether a claim's holder proved its identity through the authenticated
/// contract (descriptor MAC + handshake) — never through port liveness.
public enum AuthenticationObservation: String, Sendable, Equatable {
    case authenticated
    case unauthenticated
}
