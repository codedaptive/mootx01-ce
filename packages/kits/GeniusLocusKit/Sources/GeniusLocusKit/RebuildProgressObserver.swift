// RebuildProgressObserver.swift
//
// The host observer of a basis retrain's progress reports (`RebuildProgress`).

/// A host's rebuild progress observer (`GeniusLocusKit.setRebuildProgressObserver`):
/// called on the kit actor once per report.
public typealias RebuildProgressObserver = @Sendable (RebuildProgress) -> Void
