// MissionContextTests.swift
//
// MissionContext (MissionContext.swift), in the identifier-type suite.

import Testing
import Foundation
@testable import QueueKit

extension IdentifierTypeTests {

    // MARK: - MissionContext

    @Test func missionContextFullRoundTrip() throws {
        let ctx = MissionContext(
            missionPath: "missions/example-mission.md",
            worktree: "/tmp/worktrees/qk-queuekit-test-leg",
            branch: "stream/qk-queuekit-test-leg",
            autonomyProfile: "supervised",
            riskClass: "test-only",
            baseCommit: "16c0579",
            priorTrajectoryID: "traj-007",
            inheritedSkills: ["mission-scoping", "swift-testing"])
        let data = try JSONEncoder().encode(ctx)
        let decoded = try JSONDecoder().decode(
            MissionContext.self, from: data)
        #expect(decoded == ctx)
        #expect(decoded.priorTrajectoryID == "traj-007")
        #expect(decoded.inheritedSkills == ["mission-scoping", "swift-testing"])
    }

    @Test func missionContextDefaults() {
        // priorTrajectoryID and inheritedSkills have defaults.
        let ctx = MissionContext(
            missionPath: "m",
            worktree: "w",
            branch: "b",
            autonomyProfile: "a",
            riskClass: "r",
            baseCommit: "c")
        #expect(ctx.priorTrajectoryID == nil)
        #expect(ctx.inheritedSkills.isEmpty)
    }
}
