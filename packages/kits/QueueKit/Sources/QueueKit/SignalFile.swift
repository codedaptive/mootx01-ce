// SignalFile.swift
//
// The signal file a completion writes to done/ before the job file moves.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

// MARK: - Signal file encoding (SPEC B-4, C-7)

public struct SignalFile: Sendable, Codable {
    public let jobID: JobID
    public let status: ObservationStatus
    public let artifacts: [ArtifactRef]
    public let completedAt: HLC

    public init(
        jobID: JobID,
        status: ObservationStatus,
        artifacts: [ArtifactRef],
        completedAt: HLC
    ) {
        self.jobID = jobID
        self.status = status
        self.artifacts = artifacts
        self.completedAt = completedAt
    }

    private enum CodingKeys: String, CodingKey {
        case job_id, status, artifacts, completed_at
    }

    private enum HLCKeys: String, CodingKey {
        case physical_time, logical_count, node_id
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.jobID = JobID(rawValue: try c.decode(String.self, forKey: .job_id))
        self.status = try c.decode(ObservationStatus.self, forKey: .status)
        self.artifacts = try c.decode([ArtifactRef].self, forKey: .artifacts)
        let h = try c.nestedContainer(
            keyedBy: HLCKeys.self, forKey: .completed_at)
        let phys = try WholeNumberField.decode(h, forKey: .physical_time, in: Int64.min...Int64.max, from: decoder)
        let logical = Int32(try WholeNumberField.decode(h, forKey: .logical_count, in: Int64(Int32.min)...Int64(Int32.max), from: decoder))
        let nodeUnsigned = UInt32(try WholeNumberField.decode(h, forKey: .node_id, in: 0...Int64(UInt32.max), from: decoder))
        self.completedAt = HLC(
            physicalTime: phys,
            logicalCount: logical,
            nodeID: Int32(bitPattern: nodeUnsigned))
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(jobID.rawValue, forKey: .job_id)
        try c.encode(status, forKey: .status)
        try c.encode(artifacts, forKey: .artifacts)
        var h = c.nestedContainer(keyedBy: HLCKeys.self, forKey: .completed_at)
        try h.encode(completedAt.physicalTime, forKey: .physical_time)
        try h.encode(completedAt.logicalCount, forKey: .logical_count)
        try h.encode(UInt32(bitPattern: completedAt.nodeID), forKey: .node_id)
    }
}
