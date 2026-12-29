import Foundation

/// Type-erased metadata for a recipe, readable without invoking it. Codable,
/// so it serializes as an MCP tool or listing payload.
public struct RecipeDescriptor: Sendable, Equatable, Codable {
    /// Stable recipe name (e.g. "grounded_synthesis"). Matches the
    /// recipe's own `name` and the MCP tool stem.
    public let name: String
    /// Recipe version string.
    public let version: String
    /// One-line human-readable description.
    public let description: String
    /// The NeuronKit capabilities the recipe sequences.
    public let requiredCapabilities: [NeuronKitCapability]

    public init(
        name: String,
        version: String,
        description: String,
        requiredCapabilities: [NeuronKitCapability]
    ) {
        self.name = name
        self.version = version
        self.description = description
        self.requiredCapabilities = requiredCapabilities
    }

    /// Project a live recipe into its descriptor.
    public init(_ recipe: some Recipe) {
        self.init(
            name: recipe.name,
            version: recipe.version,
            description: recipe.description,
            requiredCapabilities: recipe.requiredCapabilities)
    }
}
