// FrozenResidentRefusal.swift
// The resident daemon's refusal of a frozen estate posture.

import AriaMCP

/// The resident daemon's refusal of a frozen estate posture (ARIA_MCP_SPEC §7.3).
///
/// The daemon is an HTTP resident whose background workers write to the estate, so a
/// frozen posture cannot be honoured there; it is refused at startup, before anything
/// binds or opens. The line is AriaMcpKit's shared frozen+HTTP refusal
/// (`EstatePosture.frozenHTTPRefusalLine(host:)`), the same one `mootx01 serve` prints in
/// both ports (ServeCommand.swift and rust/src/commands/serve.rs), with the daemon naming
/// itself as host (`CommunityResidentMain.host`), so the wording is the same and only the
/// host differs.
enum FrozenResidentRefusal {
    static let message = EstatePosture.frozenHTTPRefusalLine(host: CommunityResidentMain.host)

    /// The refusal message when `environment` resolves to a frozen posture, else nil.
    /// The daemon takes no `--frozen` flag, so only the environment decides.
    static func refusal(environment: [String: String]) -> String? {
        EstatePosture.resolve(frozenFlag: false, environment: environment) == .frozen ? message : nil
    }
}
