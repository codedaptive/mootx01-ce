#if os(macOS)
import Foundation

extension MootAIChild {
    public func health() async -> MootAIHealth? {
        var answers: [MootAIHealth] = []
        for child in modelChildrenInKeyOrder() {
            if let answer = await child.health() { answers.append(answer) }
        }
        guard !answers.isEmpty else { return nil }
        let slots = answers.compactMap(\.slots)
        let bytes = answers.compactMap(\.residentBytes)
        return MootAIHealth(
            slots: slots.isEmpty ? nil : ChipSlotCount(neuralEngine: slots.map(\.neuralEngine).reduce(0, +),
                                                       gpu: slots.map(\.gpu).reduce(0, +),
                                                       cpu: slots.map(\.cpu).reduce(0, +)),
            loadStates: answers.flatMap(\.loadStates).sorted { $0.model < $1.model },
            residentBytes: bytes.isEmpty ? nil : bytes.reduce(0, +))
    }
}
#endif
