// JevJudgeCommand.swift
//
// `mootx01 jev-judge`: the optional cloud fact judge (Jev, TypeSafe
// `jev-latest`), shaped like `recall-effort`. Its two settings are rows of the
// estate's preferences table (`fact_judge_jev.switch`, `fact_judge_jev.key`):
//
//   jev-judge                     print the setting: `jev_judge <on|off> (<origin>); key <set|not set>`
//   jev-judge on|off              turn the judge on or off, print the line read back
//   jev-judge --key-stdin         read the TypeSafe API key from standard input (one line), print the line
//   jev-judge --clear-key         remove the key, print the line
//   --allow-plaintext-key         store a key on an estate that keeps its preferences in clear
//
// Off by default: nothing leaves the machine until a key is set and the judge
// is on. The key is read from standard input, never from the command line
// (where the shell history and the process table would keep it), and no
// output, refusal or log line ever shows it: a read shows only whether a key
// is set. The key and turning the judge on are set only here, never through an
// MCP tool. On an estate that stores its preferences in clear (a
// plaintext estate, or PostgreSQL without row encryption) a key is refused
// unless `--allow-plaintext-key` is given (benchmark estates opt
// in). `--db <value>` selects the estate the way `preference` does.
// Turning the judge off or clearing the key stops it at once in a running
// server (the judge reads the key in force before each request); turning it on
// takes effect when the server next builds its fact extractor. A refused change
// prints the reason on stderr and exits 1 before the estate is opened.

import ArgumentParser
import Foundation
import GeniusLocusKit

struct JevJudgeCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "jev-judge",
        abstract: "Read or set the optional cloud fact judge (Jev): on or off, and its TypeSafe API key.",
        discussion: "When a key is set and the judge is on, the fact judge asks TypeSafe's jev-latest whether each extracted fact is true, sending the span text, the fact and the template's meaning, and keeps the fact when Jev's p(true) reaches its template group's cut. A source that is private, secret, not exportable or imported from a vault is never sent, and any failure (offline, timeout, rate limit, a bad answer) leaves the fact to the on-device judge. Off by default. The key is read from standard input with --key-stdin and is never shown; it is set only here, never through an MCP tool. On an estate that stores its preferences in clear (a plaintext estate, or PostgreSQL without row encryption) a key is refused unless --allow-plaintext-key is given (benchmark estates opt in). Turning the judge off or clearing the key stops it at once in a running server; turning it on takes effect when the server next builds its fact extractor (at its start, or when fact extraction is turned on)."
    )

    @Argument(help: "on or off. Omit to print the setting (or to change only the key).")
    var judge: String?

    @Flag(name: .customLong("key-stdin"), help: "Read the TypeSafe API key from standard input (one line).")
    var keyStdin = false

    @Flag(name: .customLong("clear-key"), help: "Remove the stored key.")
    var clearKey = false

    @Flag(name: .customLong("allow-plaintext-key"), help: "Store the key on an estate that keeps its preferences in clear.")
    var allowPlaintextKey = false

    @Option(name: .long, help: "Estate whose preferences table holds the setting: a registered name, or a pathname for a transient estate. Default: the active estate.")
    var db: String?

    /// One line of standard input. On a terminal the key is typed with echo
    /// off after a prompt on stderr, so it never lands in the scrollback
    /// piped input is read as it comes.
    static func readKeyLine() -> String {
        guard isatty(STDIN_FILENO) == 1 else { return readLine(strippingNewline: true) ?? "" }
        Mootx01Output.standardError("TypeSafe API key: ") { FileHandle.standardError.write(Data("TypeSafe API key: ".utf8)); return true }
        var saved = termios()
        let haveSaved = tcgetattr(STDIN_FILENO, &saved) == 0
        if haveSaved {
            var quiet = saved
            quiet.c_lflag &= ~(tcflag_t(ECHO) | tcflag_t(ECHONL))
            _ = tcsetattr(STDIN_FILENO, TCSAFLUSH, &quiet)
        }
        let line = readLine(strippingNewline: true) ?? ""
        if haveSaved { _ = tcsetattr(STDIN_FILENO, TCSAFLUSH, &saved) }
        Mootx01Output.standardError("\n") { FileHandle.standardError.write(Data("\n".utf8)); return true }
        return line.hasSuffix("\r") ? String(line.dropLast()) : line
    }

    func run() async throws {
        do {
            // Every check runs before the key is read or the estate opened.
            if let judge, judge != "on", judge != "off" { throw JevJudgeSettingError.unknownSwitch }
            if keyStdin && clearKey { throw JevJudgeSettingError.keyAndClear }
            let key: String?
            if keyStdin {
                let line = Self.readKeyLine()
                guard !line.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { throw JevJudgeSettingError.emptyKey }
                key = line
            } else {
                key = nil
            }
            let (judge, clearKey, allowPlaintextKey) = (self.judge, self.clearKey, self.allowPlaintextKey)
            let output = try await withOpenEstate(db: db, command: "jev-judge") { kit, handle in
                // Only a preferences-table failure is reworded; choosing and opening the estate keep their own errors.
                do {
                    return try await jevJudgeOutput(judge: judge, key: key, clearKey: clearKey,
                                                    allowPlaintextKey: allowPlaintextKey,
                                                    table: try await kit.preferenceTable(for: handle), now: Date())
                } catch let refused as JevJudgeSettingError {
                    throw refused
                } catch {
                    throw PreferencesUnreadable()
                }
            }
            print(output)
        } catch let error as JevJudgeSettingError {
            let text = "\(error)\n"
            Mootx01Output.standardError(text) { FileHandle.standardError.write(Data(text.utf8)); return true }
            throw ExitCode.failure
        } catch is PreferencesUnreadable {
            // A preferences-table failure, worded without the storage's detail.
            let text = "\(Self.unreadable)\n"
            Mootx01Output.standardError(text) { FileHandle.standardError.write(Data(text.utf8)); return true }
            throw ExitCode.failure
        }
    }

    /// A preferences-table read or write that failed; its detail is not shown.
    struct PreferencesUnreadable: Error {}

    /// The text printed in place of a storage failure's detail.
    static let unreadable = "the estate preferences could not be read or written"
}
