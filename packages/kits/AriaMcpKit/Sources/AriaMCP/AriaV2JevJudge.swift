// AriaV2JevJudge.swift — the optional cloud fact judge (Jev) as MCP tools.
//
// Shaped like the recall settings tools (`AriaV2RecallSettings`): a status and
// a set tool over the served estate's preferences rows `fact_judge_jev.switch`
// and `fact_judge_jev.key` (GeniusLocusKit `EstatePreferenceTable`).
//
// - `moot_jev_judge_status` takes no argument and reports the switch in force,
//   its origin and whether a key is set: never the key. A pure read (effect
//   `read`, the frozen read set).
// - `moot_jev_judge_set` takes `judge` (`off` only) and `clear_key` (`true`),
//   at least one; it writes the rows and reports the origin read back, with
//   the state the call did not set. A mutation: a frozen serve refuses it.
//
// The key and turning the judge on are CLI-only:
// `mootx01 jev-judge on` and `mootx01 jev-judge --key-stdin`. A key passed
// through an MCP tool would sit in the AI client's transcript, and text that
// reaches the model (a prompt injection) could otherwise turn egress on. So no
// tool argument carries a key, and `judge: on` is refused with the command to
// run instead; MCP can only stop egress (turn the judge off, clear the key).
//
// Off by default: nothing leaves the machine until a key is set and the judge
// is on. No refusal, envelope or text carries the key. Turning the judge off or
// clearing the key stops it at once in a running server (the judge reads the
// key in force before each request). It is not an ARIA verb modifier: no
// recall or capture argument carries it.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

/// Typed core of the two Jev judge setting tools.
public enum AriaV2JevJudge {
    /// Reports the Jev judge setting.
    public static let statusToolName = "moot_jev_judge_status"
    /// Changes the Jev judge setting.
    public static let setToolName = "moot_jev_judge_set"

    /// A status call: `{}` only, worded as the recall status tools word it.
    public struct StatusRequest: Sendable, Equatable {
        public init(arguments: [String: JSONValue]) throws {
            if let argument = arguments.keys.sorted().first {
                let message = "\(statusToolName) is inspection-only in ARIA v2 and accepts no arguments"
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: message,
                    data: .object([
                        "code": .string("invalid_argument"),
                        "path": .string(AriaV2InvalidArgument.jsonPathMember(argument)),
                        "message": .string(message),
                        "correction": .string("Call \(statusToolName) with an empty arguments object."),
                    ])
                )
            }
        }
    }

    /// A set call: turn the judge off, clear the key, or both. Never turns
    /// the judge on and never takes a key (both CLI-only).
    public struct SetRequest: Sendable, Equatable {
        /// `off` when given; nothing else is accepted.
        public let judge: String?
        public let clearKey: Bool
        /// The caller's object: the reply names what it left out.
        let arguments: JSONValue

        /// The command a user runs to turn the judge on or set its key, named
        /// in the refusal of `judge: on`.
        static let cliCommand = "mootx01 jev-judge on (with --key-stdin to set the key)"

        public init(arguments: JSONValue) throws {
            let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["judge", "clear_key"])
            let judge = try decoder.optionalString("judge")
            let clearKey = try decoder.optionalBoolean("clear_key") ?? false
            if judge == "on" {
                throw AriaV2InvalidArgument(path: "judge", message: "turning the Jev judge on is CLI-only",
                    allowed: ["off"], correction: "Run \(Self.cliCommand) in a terminal; this tool can only turn the judge off or clear its key.").jsonRPCError
            }
            if let judge, judge != "off" {
                throw AriaV2InvalidArgument(path: "judge", message: "judge must be off", allowed: ["off"],
                    correction: "Pass off; \(statusToolName) shows the current setting.").jsonRPCError
            }
            if judge == nil && !clearKey {
                throw AriaV2InvalidArgument(path: "arguments", message: "name judge off or clear_key true",
                    correction: "Pass judge off, clear_key true, or both.").jsonRPCError
            }
            self.judge = judge; self.clearKey = clearKey; self.arguments = arguments
        }
    }

    /// The setting after a status (`shown`) or set (`saved`) call, or a refusal.
    public enum Result: Sendable, Equatable {
        case shown(JevJudgeSettingState)
        case saved(JevJudgeSettingState, arguments: JSONValue)
        case refusal(AriaV2OperationalRefusal)
    }

    /// Report the setting of the estate `handle` names on `kit`. Reads only.
    public static func execute(_ request: StatusRequest, kit: GeniusLocusKit, handle: EstateHandle) async -> Result {
        do {
            return .shown(try await kit.preferenceTable(for: handle).jevJudgeState())
        } catch {
            return .refusal(unreadable(error))
        }
    }

    /// Change the setting of the estate `handle` names on `kit`, then report
    /// it read back. The rows' `updated_at` is the call's time.
    public static func execute(_ request: SetRequest, kit: GeniusLocusKit, handle: EstateHandle) async -> Result {
        do {
            let table = try await kit.preferenceTable(for: handle)
            return .saved(try await table.setJevJudge(judge: request.judge, key: nil, clearKey: request.clearKey,
                                                      allowPlaintextKey: false, now: Date()), arguments: request.arguments)
        } catch let error as JevJudgeSettingError {
            return .refusal(AriaV2OperationalRefusal(code: "jev_judge_unwritten",
                message: "The Jev judge setting was not saved: \(error).", retryable: false,
                recovery: .object(["tool": .string(statusToolName), "arguments": .object([:])])))
        } catch {
            return .refusal(AriaV2OperationalRefusal(code: "jev_judge_unwritten",
                message: "The Jev judge setting was not saved: the estate preferences could not be written.",
                retryable: false, recovery: .object(["tool": .string(statusToolName), "arguments": .object([:])])))
        }
    }

    /// When a change reaches a running server. Wire text, shared with the Rust
    /// port: change both or neither. Turning the judge on is the CLI's; the
    /// sentence says when that takes effect.
    static let changeTakesEffect = "Turning the judge off or clearing the key stops it at once in a running server; turning it on takes effect when the server next builds its fact extractor (at its start, or when fact extraction is turned on)."

    /// A storage failure on read, worded without the storage's detail.
    private static func unreadable(_ error: any Error) -> AriaV2OperationalRefusal {
        AriaV2OperationalRefusal(code: "jev_judge_unavailable",
            message: "The estate preferences could not be read.", retryable: true)
    }
}
