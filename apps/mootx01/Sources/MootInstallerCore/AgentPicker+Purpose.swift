import Foundation

extension AgentPicker {
    public enum Purpose: Equatable, Sendable {
        case install
        case uninstall

        func preChecked(all: [MCPClient], homeDirectory: URL) -> Set<String> {
            Set(all.filter { client in
                switch self {
                case .install: return client.isPresent(homeDirectory: homeDirectory)
                case .uninstall: return client.wired(homeDirectory: homeDirectory)
                }
            }.map(\.id))
        }

        var preCheckTag: String {
            switch self {
            case .install: return " (detected)"
            case .uninstall: return " (wired)"
            }
        }
    }
}
