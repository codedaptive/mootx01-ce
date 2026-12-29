// EstateMount.swift
import Foundation
import GeniusLocusKit

/// One estate mounted next to the default estate: an estate the caller has
/// already opened into the shared kit, and the marker the host owns for it.
public struct EstateMount: Sendable {
    /// The open estate. The host closes it on stop.
    public let handle: EstateHandle
    /// The pid marker the host writes on start and removes on stop; nil writes none.
    public let marker: EstatePIDMarker?
    /// Where the mount came from; nil when the caller does not say. A skipped
    /// mount's stderr line names it from this and carries the action that
    /// removes it (both actions for a mount that is recorded and also given by
    /// `--mount`); with nil the line names the estate UUID and carries no action.
    public let provenance: MountProvenance?

    /// Creates a mount description.
    public init(handle: EstateHandle, marker: EstatePIDMarker?, provenance: MountProvenance? = nil) {
        self.handle = handle
        self.marker = marker
        self.provenance = provenance
    }
}
