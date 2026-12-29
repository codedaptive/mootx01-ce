import AriaMCPWire

/// Whether the v2 operation `toolName` declares `mode` in its own input schema,
/// so the `mode` global modifier is left to that operation's decoder.
func ariaV2OperationOwnsMode(
    toolName: String,
    environment: [String: String]
) -> Bool {
    let registry = AriaV2SelectedCatalog.registry(environment: environment)
    guard let operation = registry.operation(named: toolName),
          case .object(let schema) = operation.inputSchema,
          let propsValue = schema["properties"],
          case .object(let props) = propsValue
    else { return false }
    return props["mode"] != nil
}
