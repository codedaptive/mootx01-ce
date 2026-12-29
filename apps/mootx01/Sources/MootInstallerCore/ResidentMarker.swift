// ResidentMarker.swift
//
// The resident writer's marker, `estate.pid` in the estate directory it
// serves. A stdio `serve` reads it to decide whether to forward to a live
// resident instead of opening the estate as a second writer; `status`
// reports it; the upgrade quiesce reads it to know whether a resident must
// be stopped around a migration.
//
// The marker names the process THREE ways, one per line:
//
//   1. its pid;
//   2. its start token — the instant the kernel started that process
//      (`ProcessIdentity.startToken(of:)`), which with the pid identifies
//      one process for the life of the machine. A pid alone does not: the
//      operating system reuses the number, so a marker left by a resident that
//      exited can name whatever process holds the number next. If that is another
//      mootx01 process (for example a concurrent benchmark build's serve), a stdio
//      serve that forwarded on the pid alone would reach the install's daemon and
//      serve the caller the wrong estate;
//   3. the loopback port the resident bound, so a forward goes to THIS
//      estate's resident and never to whichever daemon holds the install's
//      port.
//
// A marker with only the first line still parses, but it never names a live
// resident (see `namesLiveResident`): it carries no start token.

import Foundation

public struct ResidentMarker: Equatable, Sendable {
    /// The resident's pid.
    public let pid: Int32
    /// The resident's start token; nil when the marker has no token line, or on a
    /// platform without a start-time source.
    public let startToken: UInt64?
    /// The loopback port the resident bound; nil when the marker has no port line.
    public let port: UInt16?

    public init(pid: Int32, startToken: UInt64?, port: UInt16?) {
        self.pid = pid
        self.startToken = startToken
        self.port = port
    }

    /// The marker for this process, bound on `port`.
    public static func current(port: UInt16) -> ResidentMarker {
        let pid = ProcessInfo.processInfo.processIdentifier
        return ResidentMarker(pid: pid, startToken: ProcessIdentity.startToken(of: pid), port: port)
    }

    /// The file text: one value per line, a trailing newline, the token and
    /// port lines present only when known.
    public var fileText: String {
        var lines = [String(pid)]
        if let startToken {
            lines.append(String(startToken))
            if let port { lines.append(String(port)) }
        }
        return lines.joined(separator: "\n") + "\n"
    }

    /// Parse marker text; nil when the first line is not a positive pid.
    public static func parse(_ text: String) -> ResidentMarker? {
        let lines = text.split(separator: "\n", omittingEmptySubsequences: false)
            .map { $0.trimmingCharacters(in: .whitespaces) }
        guard let first = lines.first, let pid = Int32(first), pid > 0 else { return nil }
        let token = lines.count > 1 ? UInt64(lines[1]) : nil
        let port = lines.count > 2 ? UInt16(lines[2]) : nil
        return ResidentMarker(pid: pid, startToken: token, port: port.flatMap { $0 > 0 ? $0 : nil })
    }

    /// The marker at `url`; nil when absent or unparseable.
    public static func read(at url: URL) -> ResidentMarker? {
        guard let text = try? String(contentsOf: url, encoding: .utf8) else { return nil }
        return parse(text)
    }

    /// Write the marker atomically.
    public func write(to url: URL) throws {
        try fileText.write(to: url, atomically: true, encoding: .utf8)
    }

    /// True when the marker names a live resident other than this process:
    /// the marker carries a start token, the pid is a live mootx01 process,
    /// and that process started at the token's instant. A marker with the
    /// pid line alone cannot be proven to name its writer — the operating
    /// system reuses pids, so it is stale whatever process
    /// holds the pid; the next resident open rewrites it with a token. A token
    /// that cannot be read for the live process is likewise a mismatch.
    public var namesLiveResident: Bool {
        guard let startToken,
              pid != ProcessInfo.processInfo.processIdentifier,
              ProcessIdentity.isLiveProcess(pid) else { return false }
        return ProcessIdentity.startToken(of: pid) == startToken
    }
}
