/// Failures the caller itself detects, independent of any transport.
public enum MootCallerError: Error, CustomStringConvertible {

    /// The peer answered with a JSON-RPC id other than the one sent. Fails
    /// closed: an unpaired result cannot be attributed to this call.
    case responseIdentifierMismatch(method: String)

    public var description: String {
        switch self {
        case .responseIdentifierMismatch(let method):
            return "The daemon answered \(method) with a JSON-RPC id that does not match the request"
        }
    }
}
