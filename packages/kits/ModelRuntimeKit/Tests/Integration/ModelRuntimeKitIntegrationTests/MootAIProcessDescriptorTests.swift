#if os(macOS)
import Darwin
import Dispatch
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("MootAI process descriptors", .serialized, .processQuiet(.exclusive))
struct MootAIProcessDescriptorTests: MootAIChildFixtures {
    @Test("spawned and failed launches release their descriptors")
    func spawnedAndFailedLaunchesReleaseTheirDescriptors() throws {
        try autoreleasepool {
            try startSleeper().stop(graceful: false)
        }
        let beforeChildren = try DescriptorProbe.openCount()
        for _ in 0..<50 {
            try autoreleasepool {
                try startSleeper().stop(graceful: false)
            }
        }
        let childrenGrowth = try DescriptorProbe.openCount() - beforeChildren

        let nonexistent = URL(fileURLWithPath: "/nonexistent-mootai-\(UUID().uuidString)")
        let beforeFailed = try DescriptorProbe.openCount()
        var failedProcesses: [Process] = []
        for _ in 0..<50 {
            autoreleasepool {
                let process = Process()
                process.executableURL = nonexistent
                failedProcesses.append(process)
                do {
                    _ = try MootAIProcess.launch(process, graceSeconds: 2)
                    Issue.record("A nonexistent executable launched")
                } catch {}
            }
        }
        let failedGrowth = try DescriptorProbe.openCount() - beforeFailed

        #expect(childrenGrowth < 20, "fd growth after 50 started children: \(childrenGrowth)")
        #expect(failedGrowth < 20, "fd growth after 50 failed launches: \(failedGrowth)")
        withExtendedLifetime(failedProcesses) {}
    }

    @Test("stop closes stdin only after the queued writes finish")
    func stopClosesStdinAfterQueuedWritesFinish() throws {
        let child = try startSleeper()
        let stdinFD = child.stdin.fileDescriptor
        var original = stat()
        try #require(fstat(stdinFD, &original) == 0)
        let held = dup(stdinFD)
        try #require(held >= 0)
        defer { close(held) }
        let gate = DispatchSemaphore(value: 0)
        child.writes.async { gate.wait() }
        defer {
            gate.signal()
            child.writes.sync {}
        }
        child.stop(graceful: false)
        #expect(DescriptorProbe.refersToSameFile(stdinFD, as: original), "stdin closed while the write queue was blocked")
        gate.signal()
        child.writes.sync {}
        #expect(!DescriptorProbe.refersToSameFile(stdinFD, as: original), "stdin is still open after the queued writes finished")
    }

    @Test("frame readers release their stdout descriptors")
    func frameReadersReleaseTheirStdoutDescriptors() throws {
        let before = try DescriptorProbe.openCount()
        var processes: [Process] = []
        for _ in 0..<50 {
            try autoreleasepool {
                let child = try startSleeper()
                processes.append(child.process)
                child.readFrames { _ in }
                child.stop(graceful: false)
            }
        }
        let deadline = ContinuousClock.now.advanced(by: .seconds(10))
        var growth = try DescriptorProbe.openCount() - before
        while growth >= 20 && ContinuousClock.now < deadline {
            usleep(10_000)
            growth = try DescriptorProbe.openCount() - before
        }
        #expect(growth < 20, "fd growth after 50 frame readers: \(growth), before: \(before), after: \(before + growth)")
        withExtendedLifetime(processes) {}
    }
}
#endif
