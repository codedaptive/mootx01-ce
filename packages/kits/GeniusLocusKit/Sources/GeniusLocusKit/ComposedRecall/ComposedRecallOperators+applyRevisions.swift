import Foundation
import LocusKit

extension ComposedRecallOperators {
    // MARK: revisions

    /// Mark explicit revisions: each unit's `replacedBy` becomes the index
    /// of a unit that revises it, by either rule:
    ///
    /// 1. an active `supersedes` tunnel whose target is a member of this
    ///    unit and whose source is a member of another unit (`supersedes`
    ///    runs from the newer drawer to the one it replaced);
    /// 2. a member whose state is superseded (`stateRaw` 16) and a member
    ///    of another unit in the same lineage whose typed state is Cluster A:
    ///    the unit holding the replacing drawer, when present.
    ///
    /// When several units revise one, the lowest index wins. Tunnels of
    /// other kinds are ignored; a unit no rule names keeps `replacedBy`
    /// nil (any value it carried is cleared, so the result depends only on
    /// these inputs).
    public static func applyRevisions(
        _ units: [ComposedUnit], supersedes tunnels: [Tunnel], drawers: [ComposedRevisionRow]
    ) -> [ComposedUnit] {
        var unitOf: [String: Int] = [:]
        for (index, unit) in units.enumerated() {
            for member in unit.members where unitOf[member.id.lowercased()] == nil {
                unitOf[member.id.lowercased()] = index
            }
        }
        var replacer = Array(repeating: Int?.none, count: units.count)
        func propose(_ replaced: Int, by replacing: Int) {
            guard replaced != replacing else { return }
            replacer[replaced] = Swift.min(replacer[replaced] ?? replacing, replacing)
        }
        for tunnel in tunnels where tunnel.kind == .supersedes {
            guard let source = tunnel.sourceDrawerId.flatMap({ unitOf[$0.lowercased()] }),
                  let target = tunnel.targetDrawerId.flatMap({ unitOf[$0.lowercased()] }) else { continue }
            propose(target, by: source)
        }
        var living: [String: [Int]] = [:]
        for row in drawers where State(rawValue: row.stateRaw)?.isClusterA == true {
            guard let unit = unitOf[row.id.lowercased()] else { continue }
            living[row.lineage.lowercased(), default: []].append(unit)
        }
        for row in drawers where State(rawValue: row.stateRaw) == .superseded {
            guard let unit = unitOf[row.id.lowercased()] else { continue }
            for other in living[row.lineage.lowercased()] ?? [] { propose(unit, by: other) }
        }
        return units.enumerated().map { index, unit in
            var unit = unit
            unit.replacedBy = replacer[index]
            return unit
        }
    }
}
