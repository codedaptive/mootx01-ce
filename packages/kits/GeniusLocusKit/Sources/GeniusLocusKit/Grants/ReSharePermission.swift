/// Whether and how a grantee may re-share, per §6.
public enum ReSharePermission: Sendable, Codable, Equatable {
    case none
    case withAudit
    case free

    var signingToken: String {
        switch self {
        case .none:      return "none"
        case .withAudit: return "withAudit"
        case .free:      return "free"
        }
    }
}
