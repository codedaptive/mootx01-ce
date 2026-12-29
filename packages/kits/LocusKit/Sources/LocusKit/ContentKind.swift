import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Content kind — the shape of the drawer's content.
/// Lives in bits 6–11 of `Drawer.operationalBitmap` (6 bits, 64 values;
/// 8 used, 56 reserved). Per cookbook §2.4; the whole operational layout is
/// in DrawerOperational.swift.
///
/// Contiguous encoding: cases sit at raw values 0…7 in the order the
/// cookbook §2.4 declares them. `fingerprintOnly` serves the AmbientSample
/// noun type (see §2.5); `dataset` marks dataset handle rows.
public enum ContentKind: Int, Sendable, Codable {
    case prose = 0
    case code = 1
    case transcript = 2
    case list = 3
    case structuredJSON = 4
    case imageCaption = 5
    case fingerprintOnly = 6   // cookbook §2.4 / §2.5
    case dataset = 7           // cookbook §2.4 (contiguous, raw 7)
}
