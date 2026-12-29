/// Why no answer from the daemon could be used.
public enum ManagerSetupWindowUnavailability: Sendable, Equatable {
    /// No ready caller to the daemon exists; nothing was sent.
    case noConnection
    /// The caller returned no response to the id-bearing request.
    case unanswered
    /// The daemon answered with the JSON-RPC internal error (-32603).
    case internalError
}
