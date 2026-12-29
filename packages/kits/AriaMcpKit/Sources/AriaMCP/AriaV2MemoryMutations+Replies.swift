// The success and refusal envelopes every v2 mutation replies with.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    func success(tool: String, _ reply: AriaV2WriteConfirmation,
                         meta extra: [String: JSONValue] = [:]) -> JSONValue {
        var meta = extra
        meta["completeness"] = .string("incomplete")
        return AriaV2Envelope.success(tool: tool, effect: .write, data: reply.data, meta: meta, compactText: reply.text)
    }

    func unavailable(_ tool: String) -> JSONValue {
        AriaV2Envelope.refusal(tool: tool, error: .init(code: "mutation_unavailable", message: "The requested mutation is unavailable in the selected estate.", retryable: false))
    }

    /// Returned when a memory ID resolves to nothing admissible — either absent
    /// or above the caller's sensitivity ceiling. The wording is identical in
    /// both cases so the caller cannot oracle which condition applies.
    func notFoundRefusal(_ tool: String) -> JSONValue {
        AriaV2Envelope.refusal(tool: tool, error: .init(
            code: "memory_not_found",
            message: "No authorized memory matched the requested reference.",
            retryable: false))
    }

    /// A GATE REFUSAL is the estate saying no for a stated reason the caller
    /// can act on — "cannot reject an active memory; contest or withdraw it
    /// first" — and it is not the same thing as the estate being unavailable.
    /// Collapsing both into one message leaves the caller with no idea whether
    /// to change the call or give up.
    ///
    /// The phrase comes from `ToolDispatcher.describeGateRejection`. A sensitivity
    /// or exportability correction's typed `VerbError.disciplineViolation` also
    /// uses that table when `from == to` decodes to a non-active `RowState`.
    /// Classification keys on the case and state shape, not the reason, which is
    /// display text. An active state or unassigned raw stays `mutation_unavailable`
    /// unless the existing string path recognises a gate transition. Other failures
    /// also fall through to that path, so internal wording never leaks to a caller.
    ///
    /// Every lower-kit call of these mutations (update, withdraw, erase, confirm,
    /// move, link, review) routes its failure through here, except erase's
    /// `VerbError.everAcceptedRefused` (a direct `gate_refused` reply) and
    /// review's endpoint `kit.getDrawers` read (a direct `unavailable`). Every
    /// row but the tombstone's was resolved under the caller's ceiling before
    /// the lower call; the tombstone resolves by identity only, and its
    /// storage transaction checks the caller's unlock before S-3 and the gate,
    /// so a refusal it names is always for a row within the unlock. Naming the
    /// state leaks nothing the caller could not read.
    func refusal(_ tool: String, verb: String, error: any Error) -> JSONValue {
        let reason: String
        if (verb == "correct_sensitivity" || verb == "correct_exportability"),
           let verbError = error as? VerbError,
           case let .disciplineViolation(_, from, to, _) = verbError,
           from == to,
           let rawState = UInt8(exactly: from),
           let state = RowState(rawValue: rawState),
           state != .active {
            reason = "illegal state transition: \(state) --mutate-->"
        } else {
            reason = String(describing: error)
        }
        guard let phrase = ToolDispatcher.describeGateRejection(
            verb: verb, reason: reason) else {
            return unavailable(tool)
        }
        return AriaV2Envelope.refusal(
            tool: tool,
            error: .init(code: "gate_refused", message: phrase, retryable: false))
    }
}
