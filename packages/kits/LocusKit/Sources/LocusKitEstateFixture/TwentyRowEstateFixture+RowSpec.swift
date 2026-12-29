import Foundation
import MootProductIdentity
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

extension TwentyRowEstateFixture {

    /// The twenty drawers, declared as data so the shape is auditable at a
    /// glance and stays stable across runs.
    ///
    /// The four provenance tiers are pinned to specific labels
    /// (`row-normal-tier`, `row-elevated-tier`, `row-restricted-tier`,
    /// `row-secret-tier`) so the manifest can report one id per tier. The other
    /// sixteen are normal or elevated only, never restricted or secret, so a
    /// consumer counting "rows a default recall gate admits" gets a stable
    /// answer.
    struct RowSpec {
        let label: String
        let wing: String
        let room: String
        let content: String
        let provenance: Sensitivity
    }

    static let rowSpecs: [RowSpec] = {
        var specs: [RowSpec] = [
            // The four tier anchors. One per tier, exactly as the manifest promises.
            RowSpec(label: "row-normal-tier", wing: wings[0], room: rooms[0],
                    content: "fixture row at provenance normal tier", provenance: .normal),
            RowSpec(label: "row-elevated-tier", wing: wings[0], room: rooms[1],
                    content: "fixture row at provenance elevated tier", provenance: .elevated),
            RowSpec(label: "row-restricted-tier", wing: wings[1], room: rooms[2],
                    content: "fixture row at provenance restricted tier", provenance: .restricted),
            RowSpec(label: "row-secret-tier", wing: wings[1], room: rooms[2],
                    content: "fixture row at provenance secret tier", provenance: .secret),
        ]
        // Sixteen filler rows, round-robin across wings and rooms so the node
        // tree has real breadth. Alternating normal/elevated keeps every filler
        // row below the redaction boundary.
        for index in 0..<16 {
            specs.append(RowSpec(
                label: "row-filler-\(String(format: "%02d", index))",
                wing: wings[index % wings.count],
                room: rooms[index % rooms.count],
                content: "fixture filler row \(String(format: "%02d", index))",
                provenance: index.isMultiple(of: 2) ? .normal : .elevated
            ))
        }
        return specs
    }()
}
