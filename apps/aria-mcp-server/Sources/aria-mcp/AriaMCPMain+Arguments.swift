extension AriaMCPMain {
    /// The two arguments the binary takes, plus `--help`. Anything else is a
    /// usage error: this server has no other configuration on its command
    /// line, and a refused line exits with `usageExitCode`.
    struct Arguments: Equatable {
        var db: String?
        var inMemory = false
        /// `--help` or `-h` was given: print the usage line and exit 0
        /// without opening a catalog or an estate.
        var help = false

        static let usage = "usage: aria-mcp [--db <name>|<dir>/<name>] [--in-memory]"

        /// The exit code for a refused command line. Supervisors script on it,
        /// so it is a fixed value.
        static let usageExitCode: Int32 = 1

        init(_ arguments: [String]) throws {
            var rest = arguments[...]
            while let argument = rest.popFirst() {
                switch argument {
                case "--db":
                    // Three refusals, all so a mistyped line never serves the
                    // wrong estate: a missing value; a value that is itself a
                    // flag (`--db --in-memory` would otherwise name an estate
                    // "--in-memory"); and a repeat (two estates named, neither
                    // of them unambiguously the one wanted).
                    guard db == nil else { throw UsageError("--db given twice") }
                    guard let value = rest.popFirst() else {
                        throw UsageError("--db requires a value")
                    }
                    guard !value.hasPrefix("--") else {
                        throw UsageError("--db requires an estate name, got the flag '\(value)'")
                    }
                    db = value
                case "--in-memory":
                    inMemory = true
                case "--help", "-h":
                    help = true
                default:
                    throw UsageError("unexpected argument '\(argument)'")
                }
            }
        }

        struct UsageError: Error, Equatable, CustomStringConvertible {
            let reason: String
            init(_ reason: String) { self.reason = reason }
            var description: String { "\(reason). \(Arguments.usage)" }
        }
    }
}
