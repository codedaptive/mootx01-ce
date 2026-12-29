import Foundation
import SubstrateTypes
import LocusKit

// MARK: - Re-exported LocusKit frames
//
// The GLK verb surface accepts the same frame shapes LocusKit defines
// for its verbs. Re-exporting via typealias gives callers a single
// import (`import GeniusLocusKit`) and a single namespace while
// keeping one source of truth for the frame fields. When LocusKit
// expands a frame, the GLK surface follows without a parallel declaration.

/// Slots for the `capture` verb at the GLK surface. Identical to
/// `LocusKit.CaptureFrame`; re-exported so callers do not need to
/// import LocusKit alongside GeniusLocusKit.
public typealias CaptureFrame = LocusKit.CaptureFrame
