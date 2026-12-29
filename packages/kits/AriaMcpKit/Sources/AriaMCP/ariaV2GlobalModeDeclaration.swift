import AriaMCPWire
import ServingLib

/// Return the call-local global mode declaration, excluding operations whose
/// input schema owns the `mode` argument for its own business semantics.
func ariaV2GlobalModeDeclaration(
    toolName: String,
    arguments: [String: JSONValue],
    environment: [String: String]
) -> ModeDeclaration? {
    guard case .string(let rawMode) = arguments["mode"],
          !ariaV2OperationOwnsMode(toolName: toolName, environment: environment)
    else { return nil }
    return ModeDeclaration.parse(rawMode)
}
