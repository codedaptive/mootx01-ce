/// Errors surfaced while loading or validating a bridge config.
/// `missingField` carries the dotted path of the absent required field (for
/// example `verbMap.write` or `backend.name`) so failures are diagnosable at
/// load time rather than at first use. The path does not say which backend
/// (`backendA` or `backendB`) it came from.
enum ConfigError: Error, Sendable, Equatable, CustomStringConvertible {
    case missingField(String)
    case unknownPrimary(String)

    var description: String {
        switch self {
        case .missingField(let path): return "config: missing required field \(path)"
        case .unknownPrimary(let name):
            return "config: primary=\"\(name)\" names no configured backend"
        }
    }
}
