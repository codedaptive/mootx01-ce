import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

struct FactQualificationRoute {
    let shapedResult: ShapedFactResult?
    let excludedShapeIDs: [String]
    let qualificationWorkKey: String?
    let filteredNegative: Bool
}
