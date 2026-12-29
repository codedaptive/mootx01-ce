import Foundation

extension CodexMemoryDisable {
    public enum Failure: Error, Equatable, CustomStringConvertible {
        case unreadableSnapshot(path: String)
        case unreadableCodexConfig(path: String)
        case unwritableCodexConfig(path: String)
        case writeFailed(path: String)

        public var description: String {
            switch self {
            case .unreadableSnapshot(let path): "cannot read the Codex memory snapshot at \(path)"
            case .unreadableCodexConfig(let path): "cannot read \(path)"
            case .unwritableCodexConfig(let path): "cannot write \(path)"
            case .writeFailed(let path): "writing \(path) failed"
            }
        }
    }
}
