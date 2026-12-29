import Foundation
import MootProductIdentity
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

extension TwentyRowEstateFixture {

    /// The six knowledge-graph facts, each anchored to a specific drawer label
    /// so provenance is real rather than dangling.
    struct FactSpec {
        let label: String
        let subject: String
        let predicate: String
        let object: String
        /// Label of the drawer this fact was derived from.
        let sourceRowLabel: String
    }

    static let factSpecs: [FactSpec] = [
        FactSpec(label: "fact-01", subject: "fixture", predicate: "hasTier",
                 object: "normal", sourceRowLabel: "row-normal-tier"),
        FactSpec(label: "fact-02", subject: "fixture", predicate: "hasTier",
                 object: "elevated", sourceRowLabel: "row-elevated-tier"),
        FactSpec(label: "fact-03", subject: "fixture", predicate: "hasTier",
                 object: "restricted", sourceRowLabel: "row-restricted-tier"),
        FactSpec(label: "fact-04", subject: "fixture", predicate: "hasTier",
                 object: "secret", sourceRowLabel: "row-secret-tier"),
        FactSpec(label: "fact-05", subject: "fixture", predicate: "wingCount",
                 object: "three", sourceRowLabel: "row-filler-00"),
        FactSpec(label: "fact-06", subject: "fixture", predicate: "roomCount",
                 object: "five", sourceRowLabel: "row-filler-01"),
    ]
}
