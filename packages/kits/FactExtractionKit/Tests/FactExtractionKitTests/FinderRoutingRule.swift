import FactExtractionKit

enum FinderRoutingRule {
    struct Verdict: Equatable, Sendable {
        let passes: Bool
        let clause: String
        let differingVotes: Int
        let beyondOneByte: Int
        let unpaired: [String]
    }

    static func judge(group: FactRouterGroup, mode: FactRouterThresholdMode, labBytes: [String: [String: UInt8]],
                      productBytes: [String: [String: UInt8]], labSend: [String], productSend: [String]) -> Verdict {
        guard mode == .bins else { return verdict(false, "not bins") }
        if labSend == productSend { return verdict(true, "identical") }
        if Set(labSend) == Set(productSend) { return verdict(true, "same set") }
        guard group.templates.allSatisfy({ group.levelRules[$0] == nil }) else { return verdict(false, "level rule") }
        let votes = group.templates.flatMap { template in
            group.variants.compactMap { variant in
                group.cutBytes[variant]?[template].map { cut in
                    (lab: Int(labBytes[variant]?[template] ?? 0), product: Int(productBytes[variant]?[template] ?? 0),
                     cut: Int(cut))
                }
            }
        }
        let differing = votes.filter { ($0.lab >= $0.cut) != ($0.product >= $0.cut) }
        if !differing.isEmpty {
            let beyond = differing.filter { abs($0.lab - $0.cut) > 1 || abs($0.product - $0.cut) > 1 }.count
            return Verdict(passes: beyond == 0, clause: beyond == 0 ? "votes within 1 byte" : "votes beyond 1 byte",
                           differingVotes: differing.count, beyondOneByte: beyond, unpaired: [])
        }
        let labOnly = labSend.filter { !productSend.contains($0) }
        let productOnly = productSend.filter { !labSend.contains($0) }
        let routed = { (template: String, bytes: [String: [String: UInt8]]) in
            FactFinderRouter.bin(template: template,
                                 bytes: Dictionary(uniqueKeysWithValues: group.variants.map {
                                     ($0, bytes[$0]?[template] ?? 0)
                                 }),
                                 group: group, mode: mode)
        }
        let pairs = { (template: String, own: [String: [String: UInt8]], others: [String],
                       otherBytes: [String: [String: UInt8]]) -> Bool in
            guard let mine = routed(template, own) else { return false }
            return others.contains { other in
                routed(other, otherBytes).map { $0.bin == mine.bin && abs($0.sort - mine.sort) <= 1 } ?? false
            }
        }
        let unpaired = (labOnly.filter { !pairs($0, labBytes, productOnly, productBytes) }
            + productOnly.filter { !pairs($0, productBytes, labOnly, labBytes) }).sorted()
        return Verdict(passes: unpaired.isEmpty, clause: unpaired.isEmpty ? "paired" : "unpaired",
                       differingVotes: 0, beyondOneByte: 0, unpaired: unpaired)
    }

    private static func verdict(_ passes: Bool, _ clause: String) -> Verdict {
        Verdict(passes: passes, clause: clause, differingVotes: 0, beyondOneByte: 0, unpaired: [])
    }
}
