import Foundation

extension PalacePayloadEnvelope {
    // MARK: - Generic four-noun envelope (drawer / tunnel / KG fact / diary)

    /// Fold a `PalaceItem`'s body and its per-noun envelope-field map into the
    /// string MemPalace stores for whichever native arg carries the noun's text
    /// (a drawer's/diary's `content`/`entry`, a tunnel's `label`, a fact's
    /// `source_closet`).
    ///
    /// One envelope serves all four nouns, with the same versioned
    /// `MOOT-ENVELOPE v1` marker as the `NoteIR` drawer envelope. The payload is
    /// the field map, serialized as canonical JSON (sorted keys, no slash
    /// escaping) so both ports emit byte-identical bytes.
    ///
    /// When `fields` is empty the body is returned UNCHANGED (no empty
    /// envelope), and a plain item stays plain. A KG fact with no envelope
    /// fields sends no `source_closet` content — callers check for a
    /// non-empty result before sending. This mirrors the per-noun mapping's
    /// "ride only when there is something to carry" rule.
    ///
    /// - Parameters:
    ///   - body: the noun's native text (drawer content, diary entry, tunnel
    ///     label, or "" for a fact whose envelope rides `source_closet`).
    ///   - fields: the per-noun envelope-field map (every field with no native
    ///     MemPalace home).
    /// - Returns: `body` when `fields` is empty; otherwise body, a blank line,
    ///   then the fenced versioned envelope.
    public static func encodeFields(body: String, fields: [String: PalaceJSONValue]) throws -> String {
        guard !fields.isEmpty else { return body }
        let json = try canonicalFieldsJSON(fields)
        return "\(body)\n\n\(openMarkerPrefix)\(formatVersion)\n\(json)\n\(closeMarker)"
    }
}
