import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - manifest

    static let manifestTable = TableDeclaration(
        name: "manifest",
        columns: [
            .text("key"),
            .text("value")
        ],
        primaryKey: ["key"]
    )
}
