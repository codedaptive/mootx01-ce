import AriaMCPWire
import ServingLib

/// The success replies of `moot_hunt_contradictions` and `moot_propose_contradictions`: each
/// returns what the server minted or decided, never a value the caller sent.
///
/// A hunt is an analysis: its minted `analysis_ref`, server `expires_at` and candidate findings
/// all come back. A proposal returns the analysis expiry and, per candidate in `candidate_ids`
/// order, the server's `status` and any minted `tunnel_id` and `lifecycle`; the caller joins
/// rows to its ids by position, so neither the reference nor the candidate ids come back.
enum AriaV2ContradictionConfirmation {
    /// `server`: the hunt's `analysis_ref`, `expires_at` and `candidates`.
    static func hunt(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let result = server.objectValue ?? [:]
        let count = result["candidates"]?.arrayValue?.count ?? 0
        return AriaV2WriteConfirmation(data: server, text: "Found \(count) contradiction candidates.")
    }

    /// `server`: `analysis_ref`, `expires_at`, and `candidates` rows of `status` with
    /// `tunnel_id` and `lifecycle` when a tunnel was created or exists.
    static func propose(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let result = server.objectValue ?? [:]
        var data: [String: JSONValue] = [:]
        if let expiresAt = result["expires_at"] { data["expires_at"] = expiresAt }
        data["candidates"] = .array((result["candidates"]?.arrayValue ?? []).map { row in
            .object((row.objectValue ?? [:]).filter { $0.key != "candidate_id" })
        })
        return AriaV2WriteConfirmation(data: .object(data), text: "Recorded selected contradiction proposals.")
    }
}
