import Foundation

extension DaemonShellMain {

    /// Parsed race-mode options. Failable parse: anything not exactly the
    /// `race` grammar `run` documents is a usage error before any side effect.
    struct RaceOptions {
        let context: String
        let holdMilliseconds: UInt64

        init?(arguments: [String]) {
            var context: String?
            var hold: UInt64 = 0
            var index = 0
            while index < arguments.count {
                switch arguments[index] {
                case "--context":
                    guard index + 1 < arguments.count,
                          UUID(uuidString: arguments[index + 1]) != nil else { return nil }
                    context = arguments[index + 1]
                    index += 2
                case "--hold-ms":
                    guard index + 1 < arguments.count,
                          let parsed = UInt64(arguments[index + 1]), parsed <= 60_000 else { return nil }
                    hold = parsed
                    index += 2
                default:
                    return nil
                }
            }
            guard let context else { return nil }
            self.context = context
            holdMilliseconds = hold
        }
    }
}
