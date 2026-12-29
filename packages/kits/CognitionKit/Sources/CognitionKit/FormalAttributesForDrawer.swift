import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

// MARK: - Attribute helpers

/// Build the `FormalAttribute` set for a single recalled drawer: the
/// discovery spine (trust, lattice anchors, sensitivity) plus the filing
/// facets as tiebreakers.
///
/// Namespace "locus" is the substrate vocabulary namespace. Key is the
/// axis name. Value is the canonical lowercase camelCase Swift case name
/// (the label vocabulary: case-name rule in the FormalConcepts.swift header;
/// SPEC § 4.3 facets). The lattice anchors (udc, qid) are omitted when absent.
/// See the anchor-omission note in the FormalConcepts.swift header.
///
/// Internal (not private) so the anchor-omission and trust-vocabulary
/// behaviour can be unit-tested directly, independent of the estate's
/// capture-time I-5 constraint that forbids an empty `udcCode`.
func formalAttributesForDrawer(_ drawer: Drawer) -> [FormalAttribute] {
    var attributes: [FormalAttribute] = [
        // Spine: provenance, how the substrate qualifies the row's reliability.
        FormalAttribute(namespace: "locus", key: "trust",
                        value: trustValue(drawer.trust)),
        // Spine: access posture.
        FormalAttribute(namespace: "locus", key: "sensitivity",
                        value: sensitivityValue(drawer.adjectiveSensitivity)),
        // Tiebreakers: filing facets.
        FormalAttribute(namespace: "locus", key: "kind",
                        value: contentKindValue(drawer.contentKind)),
        FormalAttribute(namespace: "locus", key: "channel",
                        value: captureChannelValue(drawer.captureChannel)),
        FormalAttribute(namespace: "locus", key: "room",
                        value: drawer.parentNodeId),
    ]
    // Spine: about-ness, the lattice anchors that locate the drawer in knowledge
    // space. Omit-on-absent is load-bearing. An unanchored drawer contributes no
    // udc or qid attribute, so unanchored drawers are never fused by a shared empty
    // anchor. The empty string is the no-anchor sentinel for `udcCode`. `nil` is the
    // no-anchor sentinel for `wikidataQID`, and an empty qid string also counts as absent.
    if !drawer.udcCode.isEmpty {
        attributes.append(
            FormalAttribute(namespace: "locus", key: "udc", value: drawer.udcCode))
    }
    if let qid = drawer.wikidataQID, !qid.isEmpty {
        attributes.append(
            FormalAttribute(namespace: "locus", key: "qid", value: qid))
    }
    return attributes
}

private func trustValue(_ trust: Trust) -> String {
    switch trust {
    case .verbatim:  return "verbatim"
    case .observed:  return "observed"
    case .imported:  return "imported"
    case .canonical: return "canonical"
    case .derived:   return "derived"
    case .proposed:  return "proposed"
    case .ambient:   return "ambient"
    }
}

private func contentKindValue(_ kind: ContentKind) -> String {
    switch kind {
    case .prose:           return "prose"
    case .code:            return "code"
    case .transcript:      return "transcript"
    case .list:            return "list"
    case .structuredJSON:  return "structuredJSON"
    case .imageCaption:    return "imageCaption"
    case .fingerprintOnly: return "fingerprintOnly"
    case .dataset:         return "dataset"
    }
}

private func captureChannelValue(_ channel: CaptureChannel) -> String {
    switch channel {
    case .typed:        return "typed"
    case .voiced:       return "voiced"
    case .ocr:          return "ocr"
    case .importedFile: return "importedFile"
    case .sensor:       return "sensor"
    case .actuator:     return "actuator"
    }
}

private func sensitivityValue(_ sensitivity: AdjectiveSensitivity) -> String {
    switch sensitivity {
    case .normal:     return "normal"
    case .elevated:   return "elevated"
    case .restricted: return "restricted"
    case .secret:     return "secret"
    }
}
