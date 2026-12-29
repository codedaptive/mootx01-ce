/// Maps the bridge's two verbs (write, query) onto one backend's MCP tool names,
/// argument keys, and the constant write-context that backend requires.
///
/// `write` and `query` are required. The argument keys exist because tool NAMES
/// alone are not enough to drive a live call: mootx01's `moot_file_memory` needs
/// `{ content, subject, location }`, MemPalace's `mempalace_add_drawer` needs
/// `{ wing, room, content }`, and both search tools take `{ query }`. The
/// defaults match the mootx01 argument names so a minimal config still runs;
/// override per-backend when a server names its arguments differently.
struct VerbMap: Codable, Sendable, Equatable {
    /// This server's "store an entry" tool (write-classified).
    let write: String
    /// This server's "search/recall" tool (query-classified).
    let query: String

    /// The argument key under which `write` receives the entry content.
    /// Default `content` (mootx01 `moot_file_memory`, MemPalace `add_drawer`).
    let contentArg: String
    /// The argument key under which `query` receives the search text.
    /// Default `query` (both servers).
    let queryArg: String
    /// Constant arguments every write call sends in addition to the content.
    /// Different servers require different fixed write context: mootx01's
    /// `moot_file_memory` requires `location`, its placement key, and accepts an optional
    /// `wing`; MemPalace's `mempalace_add_drawer` requires two (`wing` + `room`). A map (not a
    /// single key) covers both without a per-server special case. Default:
    /// `{ "wing": "bridge", "location": "mirror" }`, the mootx01 write case: `location` is
    /// what mootx01 requires, and `wing` is one it accepts. Set to `{}` for a write tool that
    /// needs only content.
    let constantArgs: [String: String]
    /// How this server's write reply proves a mirrored write was stored. Read only by the
    /// B-6 write confirmation on the secondary; query replies are relayed unparsed.
    /// Default: `mootText`.
    let resultFormat: ResultFormat
    /// The argument key under which `write` requires a one-sentence subject, or
    /// nil when the write tool takes none. mootx01's `moot_file_memory`
    /// requires `subject` (≤120 characters) and refuses a call without it, so a
    /// mirrored write from a server that has no subject notion must carry one
    /// the bridge derives from the content (its first line, cut to the limit).
    /// MemPalace's `mempalace_add_drawer` takes none. Default: nil.
    let subjectArg: String?

    init(write: String,
         query: String,
         contentArg: String = "content",
         queryArg: String = "query",
         constantArgs: [String: String] = ["wing": "bridge", "location": "mirror"],
         resultFormat: ResultFormat = .mootText,
         subjectArg: String? = nil) {
        self.write = write
        self.query = query
        self.contentArg = contentArg
        self.queryArg = queryArg
        self.constantArgs = constantArgs
        self.resultFormat = resultFormat
        self.subjectArg = subjectArg
    }

    private enum CodingKeys: String, CodingKey {
        case write, query, contentArg, queryArg, constantArgs, resultFormat, subjectArg
    }

    // Custom decoder so an absent required verb surfaces as
    // ConfigError.missingField at load time, not as a generic
    // DecodingError.keyNotFound at first use. The argument-key and result-format
    // fields default when absent so a terse config still decodes and runs.
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        guard let write = try c.decodeIfPresent(String.self, forKey: .write) else {
            throw ConfigError.missingField("verbMap.write")
        }
        guard let query = try c.decodeIfPresent(String.self, forKey: .query) else {
            throw ConfigError.missingField("verbMap.query")
        }
        self.write = write
        self.query = query
        self.contentArg = try c.decodeIfPresent(String.self, forKey: .contentArg) ?? "content"
        self.queryArg = try c.decodeIfPresent(String.self, forKey: .queryArg) ?? "query"
        self.constantArgs = try c.decodeIfPresent([String: String].self, forKey: .constantArgs)
            ?? ["wing": "bridge", "location": "mirror"]
        self.resultFormat = try c.decodeIfPresent(ResultFormat.self, forKey: .resultFormat)
            ?? .mootText
        self.subjectArg = try c.decodeIfPresent(String.self, forKey: .subjectArg)
    }
}
