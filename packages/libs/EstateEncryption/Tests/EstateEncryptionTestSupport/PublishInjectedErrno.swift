import Foundation
import Testing

/// An errno a publish test injects as the failure of `publish` (the link) or of
/// `renameNoReplace`. The case name shows in a failing test's name ("EXDEV"),
/// not a bare number.
public enum PublishInjectedErrno: CaseIterable, Sendable, CustomTestStringConvertible {
    case eperm, exdev, enotsup, eopnotsupp, eexist, eacces, eio, einval, enosys

    public var code: Int32 {
        switch self {
        case .eperm: return EPERM
        case .exdev: return EXDEV
        case .enotsup: return ENOTSUP
        case .eopnotsupp: return EOPNOTSUPP
        case .eexist: return EEXIST
        case .eacces: return EACCES
        case .eio: return EIO
        case .einval: return EINVAL
        case .enosys: return ENOSYS
        }
    }

    public var testDescription: String { String(describing: self).uppercased() }
}
