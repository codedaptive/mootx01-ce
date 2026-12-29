/// A required option, or a usage error.
func requireOption(_ name: String, in args: [String]) throws -> String {
    guard let value = optionValue(name, in: args) else {
        throw MCPError(description: "missing required option \(name)")
    }
    return value
}
