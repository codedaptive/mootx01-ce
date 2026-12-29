// CentroidRebuildProgressObserver.swift
//
// The host observer of container-centroid rebuild progress (`CentroidRebuildProgress`).

/// A host's observer of container-centroid rebuild progress
/// (`setCentroidRebuildProgressObserver`).
public typealias CentroidRebuildProgressObserver = @Sendable (CentroidRebuildProgress) -> Void
