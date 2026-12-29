import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// The storage guard for one typed candidate. A template value is checked
    /// against `library`, the active extractor's template library (the
    /// projection lives in the library, CONTRACT C15); without one it is refused.
    static func validatesCanonical(candidate: FactCandidate, value: CanonicalFactValue, source: String,
        library: FactTemplateLibrary?) -> Bool {
        if value.templatePayload != nil {
            guard let library else { return false }
            return FactTemplateProjection.validate(candidate: candidate, value: value, source: source, library: library)
        }
        guard case .accepted(let normalized) = CanonicalFactNormalizer.normalize(.init(candidate: candidate,
            polarity: value.polarity, modality: value.modality, attribution: value.attribution)) else { return false }
        return normalized == value
    }
}
