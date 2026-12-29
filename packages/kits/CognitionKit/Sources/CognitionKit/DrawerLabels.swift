import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

// MARK: - Label-table helpers

/// Canonical label for a `ContentKind` case, using the Swift case name
/// (the label vocabulary: case-name rule in the AssociationRules.swift header; SPEC § 4.3 facets).
private func contentKindLabel(_ kind: ContentKind) -> String {
    switch kind {
    case .prose:          return "kind:prose"
    case .code:           return "kind:code"
    case .transcript:     return "kind:transcript"
    case .list:           return "kind:list"
    case .structuredJSON: return "kind:structuredJSON"
    case .imageCaption:   return "kind:imageCaption"
    case .fingerprintOnly: return "kind:fingerprintOnly"
    case .dataset:         return "kind:dataset"
    }
}

/// Canonical label for a `CaptureChannel` case.
private func captureChannelLabel(_ channel: CaptureChannel) -> String {
    switch channel {
    case .typed:        return "channel:typed"
    case .voiced:       return "channel:voiced"
    case .ocr:          return "channel:ocr"
    case .importedFile: return "channel:importedFile"
    case .sensor:       return "channel:sensor"
    case .actuator:     return "channel:actuator"
    }
}

/// Canonical label for an `AdjectiveSensitivity` case.
private func sensitivityLabel(_ sensitivity: AdjectiveSensitivity) -> String {
    switch sensitivity {
    case .normal:     return "sensitivity:normal"
    case .elevated:   return "sensitivity:elevated"
    case .restricted: return "sensitivity:restricted"
    case .secret:     return "sensitivity:secret"
    }
}

/// The four categorical label strings for a single recalled drawer.
func drawerLabels(_ drawer: Drawer) -> [String] {
    [
        contentKindLabel(drawer.contentKind),
        captureChannelLabel(drawer.captureChannel),
        sensitivityLabel(drawer.adjectiveSensitivity),
        "room:\(drawer.parentNodeId)",
    ]
}
