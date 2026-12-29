// EncodeSpeed.swift
//
// The composition-layer encode-speed knob (the drains: GeniusLocusKit+drainStatuses.swift).

import CorpusKit
import Foundation
import LocusKit
import SubstrateML

/// The composition-layer encode-speed knob so consumers that import only
/// GeniusLocusKit (VaultKit's PalaceBridge, AriaMcpKit) can name the type and
/// its cases without depending on CorpusKit directly. `.foreground` /
/// `.background` select the drain's embedding QoS (the SPEED axis); write
/// strategy is size-gated separately. Maps 1:1 to `CorpusKit.EncodeSpeed` at the
/// `setEncodeSpeed` boundary (GeniusLocusKit+setEncodeSpeed.swift). (A distinct GLK enum — rather than a typealias
/// — is required because Swift forbids using an imported enum's cases in a
/// default argument value unless the defining module is imported by that file.)
public enum EncodeSpeed: Sendable {
    case foreground
    case background
}
