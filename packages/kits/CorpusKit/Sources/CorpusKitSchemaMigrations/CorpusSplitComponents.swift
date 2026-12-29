import PersistenceKit

/// The version and table layout each component has at the split, the point where a
/// profile's tables move from the profile's ledger row to their owners' rows.
///
/// These are literal copies, never reads of the live component declarations: a
/// component bump must not move the legacy ladder or the version the bootstrap
/// records. The component's own ladder runs every step after the split. They carry
/// no migrations, because nothing climbs to a frozen copy.
package enum CorpusSplitComponents {

    /// The attached profile's components at the split, in open order.
    package static var attached: [SchemaDeclaration] {
        [indexState, providerCoverage, providerConfiguration, invertedIndex, basis, counts]
    }

    /// The standalone profile's components at the split, in open order. With the
    /// `StandalonePassages` trait the list ends with the index configuration; the
    /// passage table is the optional kit `passages`, outside this list.
    package static var standalone: [SchemaDeclaration] {
#if CORPUSKIT_STANDALONE_PASSAGES
        let traitComponents = [indexConfiguration]
#else
        let traitComponents: [SchemaDeclaration] = []
#endif
        return [syncEngineState, documents] + attached + traitComponents
    }

    /// The frozen copy with `kitID`, or nil for a component the split does not have.
    package static func frozen(kitID: String) -> SchemaDeclaration? {
#if CORPUSKIT_STANDALONE_PASSAGES
        let optionalKits = [passages]
#else
        let optionalKits: [SchemaDeclaration] = []
#endif
        // The standalone list holds every attached component.
        return (standalone + optionalKits).first { $0.kitID == kitID }
    }
}
