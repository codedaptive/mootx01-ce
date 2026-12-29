// ArtifactRef.swift
//
// A completion artifact, encoded as a type/value pair.

import Foundation

public enum ArtifactRef: Sendable, Hashable, Codable {
    case filePath(String)
    case commitHash(String)
    case signalFile(String)
    case trajectoryStepID(String)

    private enum CodingKeys: String, CodingKey { case type, value }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        switch self {
        case .filePath(let v):
            try c.encode("file_path", forKey: .type)
            try c.encode(v, forKey: .value)
        case .commitHash(let v):
            try c.encode("commit_hash", forKey: .type)
            try c.encode(v, forKey: .value)
        case .signalFile(let v):
            try c.encode("signal_file", forKey: .type)
            try c.encode(v, forKey: .value)
        case .trajectoryStepID(let v):
            try c.encode("trajectory_step_id", forKey: .type)
            try c.encode(v, forKey: .value)
        }
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let type = try c.decode(String.self, forKey: .type)
        let value = try c.decode(String.self, forKey: .value)
        switch type {
        case "file_path": self = .filePath(value)
        case "commit_hash": self = .commitHash(value)
        case "signal_file": self = .signalFile(value)
        case "trajectory_step_id": self = .trajectoryStepID(value)
        default:
            throw DecodingError.dataCorruptedError(
                forKey: .type, in: c,
                debugDescription: "Unknown ArtifactRef type \(type)")
        }
    }
}
