import Foundation

enum UnencryptedCreation: Equatable, Sendable {
    case plaintext
    case off

    func notice(command: String, name: String, directory: URL) -> String {
        let created = "mootx01 \(command): created estate '\(name)' UNENCRYPTED at \(directory.path)."
        switch self {
        case .plaintext: return created + " Run `mootx01 upgrade` at any time to encrypt it."
        case .off: return created
        }
    }
}
