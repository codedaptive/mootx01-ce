import Foundation
import SubstrateTypes
import LocusKit

/// Typed input for filing one tunnel through the GLK write boundary.
/// The frame remains owned by LocusKit so endpoint and lifecycle encoding have
/// one source of truth.
public typealias TunnelCaptureFrame = LocusKit.TunnelCaptureFrame
