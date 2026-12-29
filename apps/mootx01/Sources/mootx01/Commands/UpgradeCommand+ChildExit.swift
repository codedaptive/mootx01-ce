// UpgradeCommand+ChildExit.swift
//
// How a launched convergence child ended, rendered as the Rust port's
// `ExitStatus` Display.

import Foundation

extension UpgradeCommand {
    /// How a launched convergence child ended. Renders as the Rust port's
    /// `std::process::ExitStatus` Display on Unix: `exit status: <code>` for an exit,
    /// `signal: <n> (<NAME>)` for an uncaught signal, the name dropped for a signal the
    /// Rust standard library does not name. `Process` does not report a core dump, so the
    /// Rust form's ` (core dumped)` suffix has no counterpart here.
    enum ChildExit: Equatable, Sendable, CustomStringConvertible {
        case code(Int32)
        case signal(Int32)

        var description: String {
            switch self {
            case .code(let code): return "exit status: \(code)"
            case .signal(let signal):
                return "signal: \(signal)\(Self.signalName(signal).map { " (\($0))" } ?? "")"
            }
        }

        /// The names Rust's `signal_string` gives on this target, by this platform's numbers:
        /// the shared set, plus SIGEMT and SIGINFO on Apple targets and SIGPWR and SIGSTKFLT
        /// on Linux, each under the same platform gate as the Rust standard library's. Linux
        /// defines neither SIGEMT nor SIGINFO, and Apple defines neither SIGPWR nor SIGSTKFLT,
        /// so each pair compiles only where it exists.
        private static func signalName(_ signal: Int32) -> String? {
            switch signal {
            case SIGHUP: return "SIGHUP"
            case SIGINT: return "SIGINT"
            case SIGQUIT: return "SIGQUIT"
            case SIGILL: return "SIGILL"
            case SIGTRAP: return "SIGTRAP"
            case SIGABRT: return "SIGABRT"
            case SIGBUS: return "SIGBUS"
            case SIGFPE: return "SIGFPE"
            case SIGKILL: return "SIGKILL"
            case SIGUSR1: return "SIGUSR1"
            case SIGSEGV: return "SIGSEGV"
            case SIGUSR2: return "SIGUSR2"
            case SIGPIPE: return "SIGPIPE"
            case SIGALRM: return "SIGALRM"
            case SIGTERM: return "SIGTERM"
            case SIGCHLD: return "SIGCHLD"
            case SIGCONT: return "SIGCONT"
            case SIGSTOP: return "SIGSTOP"
            case SIGTSTP: return "SIGTSTP"
            case SIGTTIN: return "SIGTTIN"
            case SIGTTOU: return "SIGTTOU"
            case SIGURG: return "SIGURG"
            case SIGXCPU: return "SIGXCPU"
            case SIGXFSZ: return "SIGXFSZ"
            case SIGVTALRM: return "SIGVTALRM"
            case SIGPROF: return "SIGPROF"
            case SIGWINCH: return "SIGWINCH"
            case SIGIO: return "SIGIO"
            case SIGSYS: return "SIGSYS"
            #if canImport(Darwin)
            case SIGEMT: return "SIGEMT"
            case SIGINFO: return "SIGINFO"
            #elseif os(Linux)
            case SIGPWR: return "SIGPWR"
            #if arch(x86_64) || arch(i386) || arch(arm) || arch(arm64)
            case SIGSTKFLT: return "SIGSTKFLT"
            #endif
            #endif
            default: return nil
            }
        }
    }
}
