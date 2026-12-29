import Foundation

extension ToolDispatcher {
    /// The owner path a once-accepted memory's refusals name:
    /// who must act, never how. No row-level erase outside the agent surface
    /// exists, so the estate owner removes such a memory only with its whole
    /// estate (moot-mgr's estate destroy). An agent that runs as the owner's
    /// user can usually reach that control, so the text names the owner and
    /// tells the agent not to act for them, and never names the destroy.
    static let everAcceptedOwnerPath = "only the estate owner can remove it; ask the owner rather than act for them"

    /// The `gate_refused` message `moot_erase_memory` returns for a memory
    /// that was ever accepted (LOCUSKIT_SPEC § S-3): an agent
    /// confirmation never erases it, whatever state it has moved to since.
    static let everAcceptedEraseMessage = "erase failed: this memory was accepted, and accepted memories are "
        + "audit-grade: no agent confirmation can erase one, even after it is contested, superseded or "
        + "withdrawn; " + everAcceptedOwnerPath

    /// Map an illegal-state-transition gate rejection to an actionable English
    /// message, or return `nil` if `reason` does not encode a gate rejection.
    ///
    /// Parses the state and verb names out of the message text produced by
    /// `GateViolation.description` → `RowStateError.description`. The canonical
    /// pattern is "illegal state transition: <state> --<verb>-->". Conservative:
    /// if parsing fails for any reason, returns `nil` so the caller falls
    /// through to the generic "\(verb) failed: \(reason)" form.
    ///
    /// Message table:
    ///
    ///     active  + reject          → "cannot reject an active memory; contest or withdraw it first"
    ///     active  + promote/accept  → "only pending memories can be accepted; this memory is already active"
    ///     accepted + reject         → "accepted memories are audit-grade and cannot be rejected
    ///                                   or erased by an agent; supersede or withdraw it instead;
    ///                                   only the estate owner can remove it; ask the owner
    ///                                   rather than act for them"
    ///     rejected + reject         → "memory is already rejected"
    ///     rejected + *              → "rejected memories cannot be mutated this way; re-file the
    ///                                   content to start a new memory"
    ///     pending  + supersede      → "cannot supersede a pending memory; confirm or reject it first"
    ///     tombstoned + *            → "memory has been permanently erased and cannot be mutated"
    ///     *        + *              → "the memory's current state (<state>) does not allow this
    ///                                   mutation; check it with moot_memory_search"
    /// Internal and static so the v2 mutation surface can reach it too.
    static func describeGateRejection(verb: String, reason: String) -> String? {
        let sentinel = "illegal state transition: "
        guard let sentinelRange = reason.range(of: sentinel) else { return nil }
        let tail = String(reason[sentinelRange.upperBound...])
        // Parse "<state> --<verb>-->" out of tail.
        guard let dashRange = tail.range(of: " --") else { return nil }
        let fromStr = String(tail[..<dashRange.lowerBound]).trimmingCharacters(in: .whitespaces)
        let afterDash = String(tail[dashRange.upperBound...])
        guard let endRange = afterDash.range(of: "-->") else { return nil }
        let gateVerb = String(afterDash[..<endRange.lowerBound]).trimmingCharacters(in: .whitespaces)

        let body: String
        switch (fromStr, gateVerb) {
        case ("active", "reject"):
            body = "cannot reject an active memory; contest or withdraw it first"
        case ("active", "promote"), ("active", "accept"):
            body = "only pending memories can be accepted; this memory is already active"
        // accepted --contest--> is legal (cookbook §9.3), so
        // only a reject from accepted takes this arm; accepted's other
        // refusals (tombstone, observe, mutate, expire) take the default.
        // The text offers no contest: leaving accepted does not
        // open the erase, and only the owner path removes the memory.
        case ("accepted", "reject"):
            body = "accepted memories are audit-grade and cannot be rejected or erased by an agent; "
                + "supersede or withdraw it instead; " + Self.everAcceptedOwnerPath
        case ("rejected", "reject"):
            body = "memory is already rejected"
        case ("rejected", _):
            body = "rejected memories cannot be mutated this way; re-file the content to start a new memory"
        case ("pending", "supersede"):
            body = "cannot supersede a pending memory; confirm or reject it first"
        case ("tombstoned", _):
            body = "memory has been permanently erased and cannot be mutated"
        default:
            body = "the memory's current state (\(fromStr)) does not allow this mutation; check it with moot_memory_search"
        }
        return "\(verb) failed: \(body)"
    }
}
