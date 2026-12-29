import Foundation

extension PalacePumpMapping {
    // MARK: - Four-noun mapping (drawer / tunnel / KG fact / diary)
    //
    // The four MemPalace tools the canonical pump drives. Verified against the
    // live server's tools/list (v3.3.3). For each noun the mapper picks the
    // tool, builds native args from the item's `nativeFields`, and folds the
    // `envelopeFields` into whichever native arg persists the noun's text — so
    // every non-native field survives and a re-import recovers the full noun.

    /// MemPalace `mempalace_add_drawer` — the drawer write tool.
    public static let addDrawerTool = "mempalace_add_drawer"
    /// MemPalace `mempalace_create_tunnel` — the tunnel write tool.
    public static let createTunnelTool = "mempalace_create_tunnel"
    /// MemPalace `mempalace_kg_add` — the KG-fact write tool.
    public static let kgAddTool = "mempalace_kg_add"
    /// MemPalace `mempalace_diary_write` — the diary write tool.
    public static let diaryWriteTool = "mempalace_diary_write"
    /// MemPalace `mempalace_get_drawer` — the drawer read-back tool (verify).
    public static let getDrawerTool = "mempalace_get_drawer"

    /// Build the MemPalace call for one ``PalaceItem``. Dispatches on the
    /// noun; the envelope is folded into the noun's text-bearing arg. Pure and
    /// byte-identical across the Swift and Rust ports.
    ///
    /// - Throws: rethrows ``PalacePayloadEnvelope`` encode failures.
    public static func call(for item: PalaceItem) throws -> PalaceCall {
        switch item.noun {
        case .drawer: return try drawerCall(item)
        case .tunnel: return try tunnelCall(item)
        case .kgFact: return try kgFactCall(item)
        case .diaryEntry: return try diaryCall(item)
        }
    }

    /// Drawer → `add_drawer(wing, room, content+envelope, added_by)`. The
    /// envelope rides `content` (add_drawer stores content verbatim), so every
    /// drawer metadata field survives and a fetch-by-id recovers the full noun.
    private static func drawerCall(_ item: PalaceItem) throws -> PalaceCall {
        let wing = item.nativeFields["wing"]?.stringValue ?? "wing_moot"
        let room = item.nativeFields["room"]?.stringValue ?? "imported"
        let content = try PalacePayloadEnvelope.encodeFields(body: item.body, fields: item.envelopeFields)
        return PalaceCall(tool: addDrawerTool, arguments: [
            "wing": .string(wing),
            "room": .string(room),
            "content": .string(content),
            // Provenance marker so a MemPalace operator can see what filed it.
            "added_by": .string(PalacePumpMapping.pumpActor),
        ])
    }

    /// Tunnel → `create_tunnel(endpoints, label+envelope)`. create_tunnel has
    /// no free-text body; the envelope rides `label`. The human label stays the
    /// visible prefix (envelopeFields carries no `label`), then the marker +
    /// JSON follow. The tunnel's kind and bitmaps — which create_tunnel cannot
    /// carry — are thereby preserved.
    private static func tunnelCall(_ item: PalaceItem) throws -> PalaceCall {
        var args: [String: PalaceJSONValue] = [:]
        // Endpoints map natively.
        for key in ["source_wing", "source_room", "target_wing", "target_room",
                    "source_drawer_id", "target_drawer_id"] {
            if let v = item.nativeFields[key] { args[key] = v }
        }
        let humanLabel = item.nativeFields["label"]?.stringValue ?? ""
        args["label"] = .string(
            try PalacePayloadEnvelope.encodeFields(body: humanLabel, fields: item.envelopeFields))
        return PalaceCall(tool: createTunnelTool, arguments: args)
    }

    /// KGFact → `kg_add(subject, predicate, object, valid_from, source_closet)`.
    ///
    /// kg_add validates subject/predicate/object as entity-name fields, each capped
    /// at MAX_NAME_LENGTH = 128 chars (verified live: a longer object is rejected
    /// with `success:false` and no triple_id). The lossless envelope is far larger
    /// than 128 chars, so it cannot ride the object. The native triple stays clean
    /// (subject, predicate, object verbatim, queryable), and the envelope (id,
    /// sourceDrawerID, bitmaps, full filedAt) rides `source_closet`, a free-form,
    /// length-unbounded field that kg_query returns verbatim. An empty envelope
    /// sends no `source_closet` at all.
    private static func kgFactCall(_ item: PalaceItem) throws -> PalaceCall {
        let subject = item.nativeFields["subject"]?.stringValue ?? ""
        let predicate = item.nativeFields["predicate"]?.stringValue ?? ""
        let object = item.nativeFields["object"]?.stringValue ?? ""
        let validFrom = item.nativeFields["valid_from"]?.stringValue ?? ""
        var args: [String: PalaceJSONValue] = [
            "subject": .string(subject),
            "predicate": .string(predicate),
            "object": .string(object),
            "valid_from": .string(validFrom),
        ]
        // The envelope rides source_closet (unbounded), never the 128-capped
        // object. encodeFields returns "" for an empty field map, so a fact
        // with no extra metadata sends no source_closet.
        let envelope = try PalacePayloadEnvelope.encodeFields(body: "", fields: item.envelopeFields)
        if !envelope.isEmpty {
            args["source_closet"] = .string(envelope)
        }
        return PalaceCall(tool: kgAddTool, arguments: args)
    }

    /// DiaryEntry → `diary_write(agent_name, entry+envelope, topic, wing)`.
    /// diary_write stores `entry` verbatim; the envelope rides it. Native
    /// agent_name/topic map directly; wing is optional (defaults to
    /// wing_<agent> on the server) so it is sent only when the source entry
    /// names one.
    private static func diaryCall(_ item: PalaceItem) throws -> PalaceCall {
        let agent = item.nativeFields["agent_name"]?.stringValue ?? "moot"
        let topic = item.nativeFields["topic"]?.stringValue ?? "general"
        let wing = item.nativeFields["wing"]?.stringValue ?? ""
        let entry = try PalacePayloadEnvelope.encodeFields(body: item.body, fields: item.envelopeFields)
        var args: [String: PalaceJSONValue] = [
            "agent_name": .string(agent),
            "entry": .string(entry),
            "topic": .string(topic),
        ]
        if !wing.isEmpty { args["wing"] = .string(wing) }
        return PalaceCall(tool: diaryWriteTool, arguments: args)
    }
}
