import FactExtractionKit

/// Rendered templates use the admitted package's existing host.
public protocol NativeFactPromptGenerator: Sendable {
    func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String
}
