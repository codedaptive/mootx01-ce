// UpgradeCommand+manifestPosture.swift
//
// The encryption the manifest records for an estate file state.

import Foundation
import GeniusLocusKit

extension UpgradeCommand {
    static func manifestPosture(
        for state: EstateOpenPosture.FileState, declared: EstateManifest.Encryption?
    ) -> EstateManifest.Encryption {
        if declared == .off { return .off }
        switch state {
        case .ciphertext: return .encrypted
        case .empty, .absent: return declared ?? .encrypted
        case .plaintext: return .plaintext
        }
    }
}
