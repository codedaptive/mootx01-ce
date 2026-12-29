import Foundation

extension ModelHost {
    public func isDead(model: String) async -> Bool {
        if let encoder = encoders[model], await encoder.isDead() { return true }
        guard let scorer = scorers[model] else { return false }
        return await scorer.isDead()
    }
}
