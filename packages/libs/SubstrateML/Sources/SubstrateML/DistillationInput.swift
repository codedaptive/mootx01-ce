// DistillationInput.swift
//
// Part of the five-stage distillation pipeline; the overview is in DistillationPipeline.swift.

import Foundation
import SubstrateTypes
import ContextDistillLib

// MARK: - DistillationPipeline core types

/// Input to the five-stage distillation pipeline.
public struct DistillationInput: Sendable {
    /// Raw text content of each memory in the cluster.
    public let memoryContents: [String]
    /// Optional timestamps; nil means uniform weighting (no temporal decay).
    public let memoryTimestamps: [Date]?
    /// UUID of the cluster being distilled (written to lineage_id on the factoid drawer).
    public let clusterID: String
    /// UUIDs of the source memory drawers (for provenance chain).
    public let sourceIDs: [String]
    /// Number of memories in the cluster.
    public var M: Int { memoryContents.count }

    public init(
        memoryContents: [String],
        memoryTimestamps: [Date]? = nil,
        clusterID: String,
        sourceIDs: [String]
    ) {
        self.memoryContents = memoryContents
        self.memoryTimestamps = memoryTimestamps
        self.clusterID = clusterID
        self.sourceIDs = sourceIDs
    }
}
