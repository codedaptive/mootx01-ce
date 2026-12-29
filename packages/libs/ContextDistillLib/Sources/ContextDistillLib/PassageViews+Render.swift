// Budgeted rendering of ordered dependency groups.

import Foundation

extension PassageViews {
    static func render(_ s: [S], _ groups: [[Int]], _ order: [Int], _ budget: Int) -> PassageViewResult {
        var spans: [[Int]] = []; var chunks: [String] = []
        for (slot, index) in order.enumerated() {
            var parts: [[Int]] = []
            if slot == 0 && groups[0][0] > 0 { parts.append([0, groups[0][0]]) }
            parts.append(groups[index]); let a = groups[slot][1]; let b = slot+1 < groups.count ? groups[slot+1][0] : s.count
            if a < b { parts.append([a, b]) }
            chunks.append(parts.map { string(Array(s[$0[0]..<$0[1]])) }.joined()); spans += parts
        }
        var taken = 0; var used = 0
        for chunk in chunks {
            let size = chunk.utf8.count
            if taken > 0 && size > budget - used { break }
            used += size; taken += 1; if used > budget { break }
        }
        return PassageViewResult(version: version, text: chunks.prefix(taken).joined(), continuation: chunks.dropFirst(taken).joined(), fullText: chunks.joined(), complete: taken == chunks.count, budgetHonored: used <= budget, budget: budget, returnedBytes: used, spans: spans, groupOrder: order)
    }
}
