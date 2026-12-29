import Foundation
#if canImport(Glibc)
import Glibc
#endif

public enum AgentPicker {

    public static func pick(
        yes: Bool,
        target: String?,
        purpose: Purpose,
        homeDirectory: URL
    ) throws -> [MCPClient] {
        try pick(
            yes: yes,
            target: target,
            purpose: purpose,
            homeDirectory: homeDirectory,
            interactive: stdinIsTerminal()
        )
    }

    static func pick(
        yes: Bool,
        target: String?,
        purpose: Purpose,
        homeDirectory: URL,
        interactive: Bool
    ) throws -> [MCPClient] {
        if let target {
            return try resolveExplicit(target: target)
        }

        let all = MCPClients.supported
        let preChecked = purpose.preChecked(all: all, homeDirectory: homeDirectory)
        if !promptNeeded(purpose: purpose, preChecked: preChecked, yes: yes, interactive: interactive) {
            return all.filter { preChecked.contains($0.id) }
        }

        if let chosen = multiselect(all: all, preChecked: preChecked, tag: purpose.preCheckTag) {
            return chosen
        }
        return promptUser(all: all, preChecked: preChecked, tag: purpose.preCheckTag)
    }

    private static func resolveExplicit(target: String) throws -> [MCPClient] {
        let ids = target.split(separator: ",").map { $0.trimmingCharacters(in: .whitespaces) }
        var result: [MCPClient] = []
        for id in ids {
            guard let client = MCPClients.supported.first(where: { $0.id == id }) else {
                throw AgentPickerError.unknownClient(id)
            }
            result.append(client)
        }
        return result
    }

    static func promptUser(
        all: [MCPClient], preChecked: Set<String>, tag: String,
        readLine: () -> String? = { Swift.readLine() },
        write: (String) -> Void = { print($0, terminator: ""); fflush(stdout) }
    ) -> [MCPClient] {
        var selected = Set(all.map(\.id).filter { preChecked.contains($0) })
        while true {
            write(fallbackPrompt(all: all, preChecked: preChecked, selected: selected, tag: tag))
            guard let line = readLine()?.trimmingCharacters(in: .whitespacesAndNewlines), !line.isEmpty else {
                return all.filter { selected.contains($0.id) }
            }
            if line.lowercased() == "a" {
                selected = Set(all.map(\.id))
                continue
            }
            for token in line.split(whereSeparator: { $0 == "," || $0.isWhitespace }) {
                guard let n = Int(token), n >= 1, n <= all.count else { continue }
                let id = all[n - 1].id
                if selected.remove(id) == nil {
                    selected.insert(id)
                }
            }
        }
    }

    static func stdinIsTerminal() -> Bool {
        isatty(STDIN_FILENO) != 0
    }

    static func isInteractiveTerminal() -> Bool {
        isatty(STDIN_FILENO) != 0 && isatty(STDOUT_FILENO) != 0
    }
}
