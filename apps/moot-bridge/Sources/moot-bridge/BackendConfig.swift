/// One MCP backend the bridge talks to. Engine-agnostic: the verbMap tells the
/// bridge which of THIS server's MCP tools mean write/query, so the bridge is not
/// hardcoded to MemPalace's or mootx01's tool names.
///
/// `command` is the full stdio launch command (an env-var prefix is honored,
/// e.g. `SOME_VAR=value mootx01 serve --db /tmp/x/scratch`). Treated at
/// CLI-argument trust level.
struct BackendConfig: Codable, Sendable, Equatable {
    let name: String
    let command: String
    let verbMap: VerbMap

    private enum CodingKeys: String, CodingKey { case name, command, verbMap }

    init(name: String, command: String, verbMap: VerbMap) {
        self.name = name
        self.command = command
        self.verbMap = verbMap
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        guard let name = try c.decodeIfPresent(String.self, forKey: .name) else {
            throw ConfigError.missingField("backend.name")
        }
        guard let command = try c.decodeIfPresent(String.self, forKey: .command) else {
            throw ConfigError.missingField("backend.command")
        }
        self.name = name
        self.command = command
        self.verbMap = try c.decode(VerbMap.self, forKey: .verbMap)
    }
}
