// GLKRecallRecorder.swift
//
// The recorder of Fixtures/glk_recall_recording.json (GLKRecordedFixture.swift
// describes the recording); runs only with CK_RECORD_GLK_FIXTURES=1.

import Foundation
import Synchronization
import Testing
@testable import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("GLKRecallRecorder")
struct GLKRecallRecorder {

    @Test("record GLK's recall output for the precise and distilled recipe tests",
          .enabled(if: ProcessInfo.processInfo.environment["CK_RECORD_GLK_FIXTURES"] == "1"))
    func recordGLKRecallFixture() async throws {
        try await withSharedCognitionLock {
            var estates: [String: (GeniusLocusKit, EstateHandle, [String])] = [:]
            var snapshots: [GLKRecallRecording.Snapshot] = []
            var realOutputs: [[RunOutput]] = []
            for plan in RecordingPlan.snapshots {
                let estate: (GeniusLocusKit, EstateHandle, [String])
                if let shared = plan.estateOf {
                    estate = try #require(estates[shared])
                } else if plan.runs.first?.recipe == "distilled" {
                    estate = try await RecordingPlan.seedDistilledEstate(capturing: plan.contents)
                } else {
                    estate = try await RecordingPlan.seedPreciseEstate(capturing: plan.contents)
                }
                let (kit, handle, ids) = estate
                estates[plan.snapshot] = estate
                if let tuning = plan.provisionedTuning {
                    try await kit.provisionRecallTuning(tuning, for: handle)
                }
                let contents = plan.estateOf.flatMap { shared in
                    RecordingPlan.snapshots.first { $0.snapshot == shared }?.contents } ?? plan.contents
                let log = SnapshotLog(.init(name: plan.snapshot, contents: contents, ids: ids))
                let reads = try await log.forwardingReads(kit: kit)
                var outputs: [RunOutput] = []
                for run in plan.runs {
                    outputs.append(try await RecordingPlan.execute(run, reads: reads, handle: handle))
                }
                try #require(log.conflicts.withLock { $0 }.isEmpty,
                             "GLK answered one request two ways: \(log.conflicts.withLock { $0 })")
                snapshots.append(log.state.withLock { $0 })
                realOutputs.append(outputs)
            }

            let root = URL(fileURLWithPath: #filePath)
                .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
                .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            let recording = GLKRecallRecording(
                source: .init(
                    glkSpecVersion: try Self.specVersion(root: root),
                    gitHead: try Self.git(["rev-parse", "HEAD"], root: root),
                    worktree: try Self.git(["status", "--porcelain"], root: root).isEmpty
                        ? "clean" : "uncommitted changes on HEAD",
                    command: "CK_RECORD_GLK_FIXTURES=1 make test-one DIR=packages/kits/CognitionKit "
                        + "SWIFT_TEST_ARGS=\"--filter GLKRecallRecorder\"",
                    inputs: RecordingPlan.snapshots),
                snapshots: snapshots)
            let data = try GLKRecallRecording.encoder().encode(recording)

            // Fidelity: the decoded bytes, replayed, give the real outputs.
            let decoded = try GLKRecallRecording.decode(data)
            for (index, plan) in RecordingPlan.snapshots.enumerated() {
                let snapshot = try #require(decoded.snapshots.first { $0.name == plan.snapshot })
                for (runIndex, run) in plan.runs.enumerated() {
                    let replayed = try await RecordingPlan.execute(
                        run, reads: await snapshot.makeReads(), handle: makeTestHandle())
                    try #require(replayed == realOutputs[index][runIndex],
                                 "\(plan.snapshot) \(run.composition ?? run.query): replay differs from the real estate")
                }
            }
            try data.write(to: GLKRecallRecording.url, options: .atomic)
        }
    }

    /// The front-matter `version` of the GeniusLocusKit SPEC.
    private static func specVersion(root: URL) throws -> String {
        let text = try String(contentsOf: root.appendingPathComponent("docs/reference/GENIUSLOCUSKIT_SPEC.md"),
                              encoding: .utf8)
        let line = try #require(text.split(separator: "\n").first { $0.hasPrefix("version:") })
        return line.dropFirst("version:".count).trimmingCharacters(in: .whitespaces)
    }

    private static func git(_ arguments: [String], root: URL) throws -> String {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/git")
        process.arguments = ["-C", root.path] + arguments
        let pipe = Pipe()
        process.standardOutput = pipe
        try process.run()
        let output = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        return String(decoding: output, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
    }
}
