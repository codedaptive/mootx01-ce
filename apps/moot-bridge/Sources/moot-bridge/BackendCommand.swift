/// A backend command parsed into environment assignments, a program, and arguments.
///
/// The parse is shell-style and deliberately small. It groups words with quotes and
/// backslash escapes, so a path containing a space can be passed as one argument. It
/// does no expansion of any kind: `$`, backtick, `*`, and `~` are ordinary characters
/// here. The only special characters are the separators, quotes, and backslash.
/// Command text is never handed to a shell.
struct BackendCommand: Equatable, Sendable {
    let environment: [EnvironmentAssignment]
    let program: String
    let arguments: [String]

    /// Parses a backend command string into its environment prefix, program, and
    /// arguments. Throws `MCPError` whose text contains the reason: "unterminated quote",
    /// "trailing backslash", "empty command", or "invalid program name".
    static func parse(_ command: String) throws -> BackendCommand {
        let tokens = try tokenize(command)
        var environment: [EnvironmentAssignment] = []
        var index = 0
        // Leading NAME=VALUE tokens are environment assignments. The first token that is
        // not one is the program, and every later token is an argument, even another NAME=VALUE.
        while index < tokens.count, let assignment = environmentAssignment(tokens[index]) {
            environment.append(assignment)
            index += 1
        }
        guard index < tokens.count else {
            throw MCPError(description: "empty command: no program name")
        }
        let program = tokens[index]
        // A program that starts with `-` would be read as an option by `env`, and one that
        // contains `=` would be read as another assignment. Both are refused here, so the
        // launch through `/usr/bin/env` always runs the program the operator named.
        // An empty token (from `''`) is refused for the same reason: it names no program.
        let scalars = program.unicodeScalars
        guard !program.isEmpty,
              scalars.first?.value != 0x2D, // "-"
              !scalars.contains(where: { $0.value == 0x3D }) // "="
        else {
            throw MCPError(description: "invalid program name \"\(program)\"")
        }
        return BackendCommand(environment: environment,
                              program: program,
                              arguments: Array(tokens[(index + 1)...]))
    }

    /// Splits the command into words. Separators are space, tab, newline, and carriage
    /// return outside quotes. A quoted empty string is a real, empty token.
    private static func tokenize(_ command: String) throws -> [String] {
        let chars = Array(command.unicodeScalars)
        var tokens: [String] = []
        var current = String.UnicodeScalarView()
        var inToken = false
        var i = 0
        while i < chars.count {
            let c = chars[i]
            switch c {
            case " ", "\t", "\n", "\r":
                if inToken {
                    tokens.append(String(current))
                    current = String.UnicodeScalarView()
                    inToken = false
                }
                i += 1
            case "\\":
                // Outside quotes a backslash escapes whatever follows it, so `a\ b` is one word.
                guard i + 1 < chars.count else {
                    throw MCPError(description: "trailing backslash in backend command")
                }
                current.append(chars[i + 1])
                inToken = true
                i += 2
            case "'":
                // Inside single quotes every character is literal, including backslash.
                inToken = true
                var j = i + 1
                while j < chars.count, chars[j] != "'" {
                    current.append(chars[j])
                    j += 1
                }
                guard j < chars.count else {
                    throw MCPError(description: "unterminated quote in backend command")
                }
                i = j + 1
            case "\"":
                // Inside double quotes a backslash escapes only `"`, `\`, `$`, and backtick.
                // Before any other character it is kept, so `"a\b"` is `a\b`.
                inToken = true
                var j = i + 1
                var closed = false
                while j < chars.count {
                    let d = chars[j]
                    if d == "\"" {
                        closed = true
                        j += 1
                        break
                    }
                    if d == "\\", j + 1 < chars.count, doubleQuoteEscapable.contains(chars[j + 1]) {
                        current.append(chars[j + 1])
                        j += 2
                    } else {
                        current.append(d)
                        j += 1
                    }
                }
                guard closed else {
                    throw MCPError(description: "unterminated quote in backend command")
                }
                i = j
            default:
                current.append(c)
                inToken = true
                i += 1
            }
        }
        if inToken {
            tokens.append(String(current))
        }
        return tokens
    }

    /// The characters a backslash escapes inside double quotes.
    private static let doubleQuoteEscapable: Set<Unicode.Scalar> = ["\"", "\\", "$", "`"]

    /// Reads a `NAME=VALUE` token. NAME must match `[A-Za-z_][A-Za-z0-9_]*`, and the split
    /// is at the first `=`, so VALUE may be empty or contain further `=` characters.
    private static func environmentAssignment(_ token: String) -> EnvironmentAssignment? {
        let scalars = Array(token.unicodeScalars)
        guard let equals = scalars.firstIndex(where: { $0.value == 0x3D }) else { return nil }
        let name = scalars[..<equals]
        guard isEnvironmentName(name) else { return nil }
        return EnvironmentAssignment(
            name: String(String.UnicodeScalarView(name)),
            value: String(String.UnicodeScalarView(scalars[(equals + 1)...])))
    }

    /// True when the scalars are a non-empty identifier: a letter or underscore, then
    /// letters, digits, or underscores.
    private static func isEnvironmentName(_ name: ArraySlice<Unicode.Scalar>) -> Bool {
        func isLetterOrUnderscore(_ s: Unicode.Scalar) -> Bool {
            (s >= "A" && s <= "Z") || (s >= "a" && s <= "z") || s == "_"
        }
        func isDigit(_ s: Unicode.Scalar) -> Bool {
            s >= "0" && s <= "9"
        }
        guard let first = name.first, isLetterOrUnderscore(first) else { return false }
        return name.dropFirst().allSatisfy { isLetterOrUnderscore($0) || isDigit($0) }
    }
}
