/// A failure to obtain a complete hosted-estates listing.
public enum HostedEstatesReadFailure: Error, Sendable, Equatable {
    /// The caller returned no response to the id-bearing request.
    case unanswered
    /// The daemon returned a JSON-RPC error with this code.
    case rpcError(code: Int)
    /// The result did not contain a hosted-estates array.
    case missingHosted
    /// A row lacked one of the six required string fields.
    case malformedEntry(index: Int)
}
