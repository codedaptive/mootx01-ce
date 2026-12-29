import FactExtractionKit

struct RuntimeFactPrompt: Codable {
    let prompt: String
    let budget: FactWorkBudget
}
