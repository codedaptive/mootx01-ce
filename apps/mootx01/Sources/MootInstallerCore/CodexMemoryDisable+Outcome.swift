import Foundation

extension CodexMemoryDisable {
    public enum Outcome: Equatable, Sendable {
        case alreadyDisabled
        case disabled
        case restored(codexConfig: String)
        case codexConfigAbsent(codexConfig: String)
        case snapshotMissing

        public var lines: [String] {
            let disabledLine = "✓ Codex Memory disabled; generated Codex memory files were not modified"
            switch self {
            case .alreadyDisabled:
                return ["· Codex Memory is already disabled"]
            case .disabled:
                return [disabledLine]
            case .restored(let path):
                return ["✓ restored only the Codex native-memory keys changed by moot-only mode in \(path)", disabledLine]
            case .codexConfigAbsent(let path):
                return ["⚠ \(path) is absent; no Codex native-memory keys were restored and no file was written", disabledLine]
            case .snapshotMissing:
                return ["⚠ moot-only mode has no native-memory snapshot; no Codex keys were restored", disabledLine]
            }
        }
    }
}
