/// Why the daemon answered without opening the setup window.
public enum ManagerSetupWindowRefusal: Sendable, Equatable {
    /// The daemon returned a JSON-RPC error with this code (other than internal error).
    case rpcError(code: Int)
    /// The result lacked a non-empty string `setup_code`.
    case malformedResult
}
