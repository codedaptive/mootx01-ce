/// The shape of a server's write reply, which decides whether a mirrored write counts as
/// stored (SPEC § 5 B-6, write confirmation). The bridge's mirror path reads it on the
/// secondary only, using that backend's own `VerbMap`. Query replies are relayed to the
/// client as the server sent them and are never parsed, so this shape does not describe
/// them.
///
/// The rule reads the first `text` item in `result.content`:
///
///   - `jsonObjects`: that text must parse as one JSON object. `idKey` names the field of
///     that object which must hold a non-empty string, the stored id. A nil `idKey` means
///     the parse alone confirms. MemPalace's `add_drawer` reply carries `drawer_id`, so its
///     config sets `idKey: "drawer_id"`. `contentKey` is required by the config decoder and
///     is not read by the bridge.
///   - `mootText`: that text must begin `filed memory <UUID>`, the mootx01 write reply.
///     Text after the UUID is not read.
enum ResultFormat: Codable, Sendable, Equatable {
    case jsonObjects(idKey: String?, contentKey: String)
    case mootText

    private enum CodingKeys: String, CodingKey { case kind, idKey, contentKey }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let kind = try c.decode(String.self, forKey: .kind)
        switch kind {
        case "jsonObjects":
            self = .jsonObjects(
                idKey: try c.decodeIfPresent(String.self, forKey: .idKey),
                contentKey: try c.decode(String.self, forKey: .contentKey))
        case "mootText":
            self = .mootText
        default:
            throw ConfigError.missingField("resultFormat.kind=\(kind)")
        }
    }

    func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        switch self {
        case let .jsonObjects(idKey, contentKey):
            try c.encode("jsonObjects", forKey: .kind)
            try c.encodeIfPresent(idKey, forKey: .idKey)
            try c.encode(contentKey, forKey: .contentKey)
        case .mootText:
            try c.encode("mootText", forKey: .kind)
        }
    }
}
