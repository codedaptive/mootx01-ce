// MootManager+Enrichment.swift
//
// FDC heading-label enrichment of community and fold descriptors.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Enrich ARIA community descriptors to the browser wire shape (community enrichment):
    /// `{id, size, dominantUdcCode}` → `{id, code, label, size}`.
    ///
    /// The dominant UDC code is resolved through the supplied facts, defaulting to
    /// `FDC.label(for:)` (bundled taxonomy — never estate content), and the
    /// code itself is passed through: the dashboard derives the community
    /// color from its digits (hundreds → hue, tens → shade, ones →
    /// brightness). The code crosses this surface on the same basis as
    /// `/api/lattice`, which already serves raw classification codes — a code
    /// is a pure function of a pinned public frame, never memory content. An
    /// empty or "000" unclassified code yields a nil label (JSON null); the default
    /// facts also give nil for MDCC or unknown codes. The input order is preserved.
    static func enrichCommunities(
        _ raw: [ARIACommunityDescriptor], fdc: any FDCFacts = LatticeFDC()
    ) -> [GraphCommunityPayload] {
        raw.map { descriptor in
            let code = descriptor.dominantUdcCode.flatMap {
                $0.isEmpty || $0 == "000" ? nil : $0
            }
            return GraphCommunityPayload(
                id: descriptor.id,
                code: code,
                label: code.flatMap { fdc.label(for: $0) },
                size: descriptor.size,
                stableKey: descriptor.stableKey,
                x: descriptor.x, y: descriptor.y, z: descriptor.z,
                foldCount: descriptor.foldCount,
                representativeIds: descriptor.representativeIds,
                classificationPurity: descriptor.classificationPurity
            )
        }
    }

    /// Enrich folds with heading labels from the supplied facts, defaulting to the
    /// bundled FDC taxonomy. Empty and "000" codes have no label; order is preserved.
    static func enrichFolds(
        _ raw: [ARIAFoldDescriptor], fdc: any FDCFacts = LatticeFDC()
    ) -> [GraphFoldPayload] {
        raw.map { descriptor in
            let code = descriptor.dominantUdcCode.flatMap {
                $0.isEmpty || $0 == "000" ? nil : $0
            }
            return GraphFoldPayload(
                stableKey: descriptor.stableKey, communityKey: descriptor.communityKey,
                code: code, label: code.flatMap { fdc.label(for: $0) }, size: descriptor.size,
                x: descriptor.x, y: descriptor.y, z: descriptor.z,
                representativeIds: descriptor.representativeIds)
        }
    }
}
