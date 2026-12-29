// BotLink+ParsePong.swift
//
// Shapes the `moot_estate_ping` pong payload into its attribution fields.

import Foundation

extension BotLink {
    /// Parse the `moot_estate_ping` pong payload into its attribution
    /// fields.
    ///
    /// The payload is text-only (verified against the live daemon: no
    /// structuredContent) and is NOT always one line: `runEstatePing`
    /// appends up to two opt-in-and-live advisory lines
    /// (`version_skew: …`, `update_available: …`) to the same text —
    /// routine pings carry them. Field extraction therefore operates on
    /// the HEAD LINE ONLY:
    /// `pong: estate <name> [<uuid>] is live — build <build>`
    /// so no field can ever absorb an advisory. The advisory lines come
    /// back separately in `advisories`; the caller decides their fate
    /// (`ping` forwards them to stderr — they are diagnostics, and stdout
    /// is machine JSON only).
    ///
    /// Every field is optional-by-parse: a field that cannot be extracted
    /// is omitted from ping output, never invented.
    ///
    /// - Parameter text: the pong content text (one line or more).
    /// - Returns: whichever of estate name, estate id, and build parsed
    ///   from the head line, plus any non-empty trailing advisory lines.
    public static func parsePong(
        _ text: String
    ) -> (estate: String?, estateId: String?, build: String?, advisories: [String]) {
        // Split ONCE, up front: every extraction below sees only line 0.
        let lines = text.split(separator: "\n", omittingEmptySubsequences: false)
        let head = lines.first.map(String.init) ?? ""
        let advisories = lines.dropFirst()
            .map { $0.trimmingCharacters(in: .whitespaces) }
            .filter { !$0.isEmpty }

        guard head.hasPrefix("pong: estate") else { return (nil, nil, nil, advisories) }

        var estate: String?
        var estateId: String?
        var build: String?

        if let open = head.firstIndex(of: "["), let close = head.firstIndex(of: "]"),
           open < close {
            let id = String(head[head.index(after: open)..<close])
            if !id.isEmpty { estateId = id }
            // The estate name sits between "pong: estate " and " [".
            let nameStart = head.index(head.startIndex, offsetBy: "pong: estate".count)
            let name = String(head[nameStart..<open])
                .trimmingCharacters(in: .whitespaces)
            if !name.isEmpty { estate = name }
        }
        if let range = head.range(of: "build ") {
            let b = String(head[range.upperBound...])
                .trimmingCharacters(in: .whitespaces)
            if !b.isEmpty { build = b }
        }
        return (estate, estateId, build, advisories)
    }
}
