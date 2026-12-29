import AriaMCPWire

import Foundation

/// The AI-client-oriented MCP tool surface.
///
/// Tools are named for AI-agent tasks, not internal ARIA grammar pairs. An AI
/// client needs to know how to file a memory, search, link, record a fact,
/// keep a journal, and query estate health — not how the ARIA grammar is
/// structured.
///
/// ## Where the list comes from
///
/// `tools(environment:)` takes the ARIA v2 selected catalog's projection for
/// the environment's vault flag, built once per flag value
/// (`AriaV2SelectedCatalog.cachedProjectedTools(vaultEnabled:)`), sorted by
/// public name, and appends the opt-in `memory` adapter tool when
/// `MOOTX01_MEMORY_TOOL=1`. The catalog is the source of the roster, and a
/// tools/list response is the authoritative census for a running build, so
/// this comment keeps no tool counts.
///
/// A reader can group the tools into families (core memory, connections,
/// knowledge graph, journal, estate and maintenance, monitoring, recall and
/// lenses, recipes, federated recall, vault, datasets), but the families are a
/// reading aid, not provenance values: every catalog descriptor takes the
/// `.interface` default (`AriaV2OperationDescriptor.init` in
/// `AriaV2OperationDescriptor.swift`), as does the `memory` adapter tool.
///
/// ## Internal-infrastructure fields are never surfaced
///
/// `udcCode`, `embeddingModelID`, `latticeAnchor`, `operationalBitmap`,
/// and `provenanceBitmap` do not appear in any tool schema. The server
/// owns those defaults so AI clients never need to know about them.

public enum ToolProjection {

    /// Product namespace prefix on every MCP tool name. Marks the surface
    /// as MOOTx01's so it never collides with another connected MCP server.
    public static let toolNamePrefix = "moot_"

    /// True when the vault MCP tool surface is enabled for the given environment.
    ///
    /// The env var `MOOTX01_VAULT` governs the choice: any value other than
    /// the literal string `"0"` (including absent/empty) means vault is ON.
    /// Default is vault-on.
    ///
    /// Takes an explicit environment dictionary so the logic is testable
    /// without mutating `ProcessInfo.processInfo.environment` (which is
    /// read-only at runtime). Production callers use `vaultEnabled` (no args).
    public static func vaultEnabled(environment: [String: String]) -> Bool {
        environment["MOOTX01_VAULT"] != "0"
    }

    /// True when the vault MCP tool surface is enabled.
    ///
    /// Reads `MOOTX01_VAULT` from the process environment. Any value other than
    /// the literal string `"0"` (including absent/empty) means vault is ON.
    /// The daemon has this variable set from the `mootx01 install --vault-on/--vault-off`
    /// flag at install time (written into the launchd plist EnvironmentVariables
    /// block so it survives restarts). Default is vault-on.
    public static var vaultEnabled: Bool {
        vaultEnabled(environment: ProcessInfo.processInfo.environment)
    }

    /// True when the Anthropic memory_20250818 adapter is enabled.
    /// Opt-in: requires MOOTX01_MEMORY_TOOL=1 (set by `mootx01 enable memory-tool`).
    /// Default (absent or any value ≠ "1") is OFF.
    public static func memoryToolEnabled(environment: [String: String]) -> Bool {
        environment["MOOTX01_MEMORY_TOOL"] == "1"
    }

    public static var memoryToolEnabled: Bool {
        memoryToolEnabled(environment: ProcessInfo.processInfo.environment)
    }

    /// True when the Apple subject rider should auto-enable at serve
    /// (ON by default). Any value of
    /// `MOOTX01_SUBJECT_RIDER` other than the literal "0" — including
    /// absent — means on; `mootx01 install --subject-rider-off` writes
    /// the "0" into the daemon's launchd env (the MOOTX01_VAULT
    /// pattern). The rider still requires the on-device model: the
    /// serve layer tolerates unavailability and continues.
    public static func subjectRiderEnabled(environment: [String: String]) -> Bool {
        environment["MOOTX01_SUBJECT_RIDER"] != "0"
    }

    public static var subjectRiderEnabled: Bool {
        subjectRiderEnabled(environment: ProcessInfo.processInfo.environment)
    }

    /// The complete advertised tool list.
    ///
    /// Order: the catalog's operations sorted by public name, then the opt-in
    /// `memory` adapter tool.
    /// Every catalog operation carries the v2 input schema defined in the ARIA v2
    /// catalog; the `memory` adapter tool carries its own schema, built by
    /// `memoryTool()` in `ToolProjection+MemoryTool.swift`.
    ///
    /// Operations that require the vault capability (the five vault tools and
    /// the `palace_import` and `json_import` operations) are omitted when
    /// `MOOTX01_VAULT=0` (installed with `--vault-off`). All other operations
    /// are unaffected. See the open 1.0 Vault posture.
    public static func tools() -> [ProjectedTool] {
        tools(environment: ProcessInfo.processInfo.environment)
    }

    /// The complete advertised tool list evaluated against an explicit
    /// environment dictionary. Used by tests that cannot mutate
    /// `ProcessInfo.processInfo.environment` (which is read-only at runtime).
    /// Production code uses `tools()` (no args).
    public static func tools(environment: [String: String]) -> [ProjectedTool] {
        // The v2 catalog contains only operations whose typed handlers are
        // executable in this build. The memory_20250818 adapter is appended
        // when the opt-in flag is present; it is classified per-command in
        // ToolMutationInventory.frozenReadCommands rather than by tool name.
        var result = AriaV2SelectedCatalog.cachedProjectedTools(
            vaultEnabled: vaultEnabled(environment: environment)
        )
        if memoryToolEnabled(environment: environment) {
            result += memoryAdapterTools()
        }
        return result
    }

    // MARK: - Anthropic memory_20250818 adapter

    private static func memoryAdapterTools() -> [ProjectedTool] {
        [memoryTool()]
    }
}
