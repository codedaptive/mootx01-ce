import Foundation
import FactExtractionKit
import LocusKit

public extension GeniusLocusKit {
    func canonicalFactValues(factIDs: [String], in handle: EstateHandle) async throws -> [String: KGFactCanonicalValue] {
        try await estate(for: handle).canonicalFactValues(factIDs: factIDs)
    }

    /// Enumerates accepted canonical values with product-owned source-work coverage.
    func queryFacts(_ query: FactQuery, in handle: EstateHandle,
                    coverageResolver: FactCoverageResolver? = nil) async throws -> FactQueryPage {
        guard query.catalogID == FactShapeCatalog.catalogID,
              query.shapeID == nil || FactShapeCatalog.shape(id: query.shapeID!) != nil,
              !query.predicateIDs.isEmpty,
              query.predicateIDs.allSatisfy({ FactShapeCatalog.shape(forPredicate: $0) != nil }) else {
            throw FactQueryError.invalidQuery("unknown canonical fact catalog, shape or predicate")
        }
        let estate = try estate(for: handle)
        let resolver: FactCoverageResolver = coverageResolver ?? { query in
            try await self.factQueryCoverage(query, in: handle)
        }
        return try await estate.queryFacts(query, coverageResolver: resolver)
    }
}
