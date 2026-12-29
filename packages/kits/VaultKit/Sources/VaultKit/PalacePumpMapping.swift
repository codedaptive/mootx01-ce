import Foundation

// PalacePumpMapping.swift — builds the per-item MemPalace `add_drawer`
// arguments from one `NoteIR`.
//
// Wing, room, and source_file are derived PER ITEM from each note. Unmappable
// fields fold into the content via PalacePayloadEnvelope. Writing the content
// alone with fixed constant args would be identical for every item.
//
// ## The native arg surface (verified against the live tool)
//
// `mempalace_add_drawer` required: `wing`, `room`, `content`.
// Optional metadata: `source_file`, `added_by`. (tools/list, v3.3.3.)
//
// ## Per-item mapping
//
//   wing        ← pathComponents.first, sanitized; estate-level fallback
//   room        ← pathComponents.second (or .last beyond the wing), sanitized;
//                 a default room when the hierarchy is one level or flat
//   content     ← PalacePayloadEnvelope.encode(body, payload): the per-item body
//                 plus the lossless envelope
//   source_file ← stableSourceKey (the idempotency key; lets a human trace
//                 the drawer back to its origin note)
//   added_by    ← a constant pump actor id (provenance, not per-item)
//
// MemPalace derives the drawer id from wing/room + a content hash, and
// dedups on it (verified: a repeat add returns the same id with
// reason "already_exists"). So a stable per-item wing/room/content makes the
// pump idempotent on the target side too: re-running the pump does not
// duplicate drawers.

/// Pure mapping from a `NoteIR` to MemPalace `add_drawer` arguments. No
/// instances — a function namespace. Deterministic and byte-identical across
/// the Swift and Rust ports.
public enum PalacePumpMapping {

    /// The `added_by` provenance value every pumped drawer carries.
    public static let pumpActor = "mootx01-pump"

    /// The wing assigned when a note has no path hierarchy to derive one
    /// from. The estate placement is unknown at the IR level, so a single
    /// stable bucket keeps such notes addressable.
    public static let defaultWing = "mootx01"

    /// The room assigned when the hierarchy is flat or one level deep (only a
    /// wing, no aspect).
    public static let defaultRoom = "general"

    /// Build the `add_drawer` arguments for one note.
    ///
    /// - Parameters:
    ///   - note: the source note.
    /// - Returns: the per-item arguments, with the unmappable fields folded
    ///   into `content` via ``PalacePayloadEnvelope``.
    /// - Throws: rethrows ``PalacePayloadEnvelope`` encode failures (a JSON
    ///   encoding error on the payload).
    public static func makeArgs(for note: NoteIR) throws -> PalaceDrawerArgs {
        let (wing, room) = placement(for: note)
        let payload = PalaceEnvelopePayload(from: note)
        let content = try PalacePayloadEnvelope.encode(body: note.flattenedBody, payload: payload)
        // source_file traces the drawer back to its origin note; never empty
        // (stableSourceKey is a required NoteIR field).
        let sourceFile = note.stableSourceKey.isEmpty ? "unknown" : note.stableSourceKey
        return PalaceDrawerArgs(
            wing: wing,
            room: room,
            content: content,
            sourceFile: sourceFile,
            addedBy: pumpActor
        )
    }

    /// Derive (wing, room) from a note's `pathComponents`, sanitizing each so
    /// the values are valid MemPalace identifiers. The mapping:
    ///
    ///   []                         → (defaultWing, defaultRoom)
    ///   [a]                        → (a, defaultRoom)
    ///   [a, b]                     → (a, b)
    ///   [a, b, c, ...]             → (a, joined(b...) )  — deeper levels are
    ///                                joined into the room with "/" so the
    ///                                hierarchy below the wing is preserved in
    ///                                the room name AND (losslessly) in the
    ///                                envelope's pathComponents.
    ///
    /// Sanitizing maps whitespace and path separators that MemPalace's id
    /// derivation would mangle to single hyphens; an empty result falls back
    /// to the default. Pure and deterministic.
    static func placement(for note: NoteIR) -> (wing: String, room: String) {
        let parts = note.pathComponents
        switch parts.count {
        case 0:
            return (defaultWing, defaultRoom)
        case 1:
            let w = sanitize(parts[0])
            return (w.isEmpty ? defaultWing : w, defaultRoom)
        default:
            let w = sanitize(parts[0])
            // Everything below the wing joins into the room with "/", keeping
            // the visible hierarchy; the exact components also survive in the
            // envelope, so this is a human-readable view, not the lossy layer.
            let roomRaw = parts[1...].map(sanitize).filter { !$0.isEmpty }.joined(separator: "/")
            return (
                w.isEmpty ? defaultWing : w,
                roomRaw.isEmpty ? defaultRoom : roomRaw
            )
        }
    }

    /// Sanitize one path component into a MemPalace-safe identifier fragment:
    /// trim, lowercase nothing (MemPalace ids are case-preserving), collapse
    /// runs of whitespace to a single hyphen, and drop characters outside a
    /// conservative set. Returns "" when nothing survives (caller substitutes
    /// the default).
    static func sanitize(_ raw: String) -> String {
        var out = ""
        var lastWasHyphen = false
        for scalar in raw.trimmingCharacters(in: .whitespacesAndNewlines).unicodeScalars {
            if CharacterSet.alphanumerics.contains(scalar) {
                out.unicodeScalars.append(scalar)
                lastWasHyphen = false
            } else if scalar == "_" || scalar == "-" {
                out.unicodeScalars.append(scalar)
                lastWasHyphen = (scalar == "-")
            } else {
                // whitespace / separators / punctuation → a single hyphen
                if !lastWasHyphen && !out.isEmpty {
                    out.append("-")
                    lastWasHyphen = true
                }
            }
        }
        // Trim a trailing hyphen the collapse may have left.
        while out.hasSuffix("-") { out.removeLast() }
        return out
    }
}
