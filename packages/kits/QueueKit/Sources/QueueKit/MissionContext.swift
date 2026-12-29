// MissionContext.swift
//
// The mission context, with default Swift Codable key synthesis (camelCase, no CodingKeys).

import Foundation

public struct MissionContext: Sendable, Codable, Hashable {
    public let missionPath: String
    public let worktree: String
    public let branch: String
    public let autonomyProfile: String
    public let riskClass: String
    public let baseCommit: String
    public let priorTrajectoryID: String?
    public let inheritedSkills: [String]

    public init(
        missionPath: String,
        worktree: String,
        branch: String,
        autonomyProfile: String,
        riskClass: String,
        baseCommit: String,
        priorTrajectoryID: String? = nil,
        inheritedSkills: [String] = []
    ) {
        self.missionPath = missionPath
        self.worktree = worktree
        self.branch = branch
        self.autonomyProfile = autonomyProfile
        self.riskClass = riskClass
        self.baseCommit = baseCommit
        self.priorTrajectoryID = priorTrajectoryID
        self.inheritedSkills = inheritedSkills
    }
}
