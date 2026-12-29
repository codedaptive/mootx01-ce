#if os(macOS)
import Darwin
import Foundation
import Testing
@testable import ModelRuntimeKit

/// The mootai child's memory probe: a child's identity by its pipes, its bytes
/// by that identity, and which owner is told them.
@Suite("MootAIMemoryProbe", .processQuiet(.shared))
struct MootAIMemoryProbeTests: MootAIChildFixtures {

/// The memory probe reads a child by its identity. This test's own `/bin/sleep`
/// is a child of this process: its identity carries its pid, and its bytes are positive.
@Test("the probe reads a child this test launched: its identity has its pid, and its bytes are positive")
func theProbeReadsAChildThisTestLaunched() async throws {
    let sleeping = try startSleeper()
    defer { sleeping.stop(graceful: false) }
    let identity = try #require(MootAIMemoryProbe.identity(ofChild: sleeping.process.processIdentifier,
                                                       holdingPeersOf: sleeping.parentPipeFDs))
    #expect(identity.pid == sleeping.process.processIdentifier)
    let bytes = try #require(MootAIMemoryProbe.residentBytes(of: identity))
    #expect(bytes > 0)
    sleeping.stop(graceful: false)
}

/// Two live children have the same parent but different pipe peers. Present B's
/// pid with A's parent ends to the exact authenticator used by launch: it must
/// reject B, while accepting A with those same ends, without forcing pid reuse.
@Test("launch authentication rejects another same-parent child with different pipes")
func theProbeRejectsAnotherChildWithDifferentPipes() throws {
    let first = try startSleeper()
    defer { first.stop(graceful: false) }
    let second = try startSleeper()
    defer { second.stop(graceful: false) }
    #expect(MootAIMemoryProbe.identity(ofChild: second.process.processIdentifier,
                                     holdingPeersOf: first.parentPipeFDs) == nil)
    let identity = try #require(MootAIMemoryProbe.identity(ofChild: first.process.processIdentifier,
                                                       holdingPeersOf: first.parentPipeFDs))
    #expect(identity.pid == first.process.processIdentifier)
    #expect(MootAIMemoryProbe.identity(ofChild: first.process.processIdentifier,
                                     holdingPeersOf: [first.parentPipeFDs[0], second.parentPipeFDs[1]]) == nil)
    #expect(MootAIMemoryProbe.identity(ofChild: first.process.processIdentifier,
                                     holdingPeersOf: [second.parentPipeFDs[0], first.parentPipeFDs[1]]) == nil)
    #expect(MootAIMemoryProbe.identity(ofChild: first.process.processIdentifier, holdingPeersOf: []) == nil)
    #expect(MootAIMemoryProbe.identity(ofChild: first.process.processIdentifier, holdingPeersOf: [-1, -2]) == nil)
}

/// The shipping launch-to-sample path with the wrong process as the candidate.
/// `MootAIChild.launch` authenticates the pid the test hook hands it, a live
/// `/bin/sleep` that is another child of this same process (same parent, live,
/// readable) but holds none of this launch's pipe peers. Parent-and-birth-time
/// authentication alone would attach that replacement and the backend would
/// report its resident bytes as the child's; the pipe-peer check must leave the
/// sample unavailable. The control launches the same scripted child without the
/// hook and is sampled, so the unavailable sample is not an artefact of the script.
@Test("a same-parent process with other pipes is never sampled as the launched child")
func aWrongCandidateIsNeverSampledAsTheLaunchedChild() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    try frames([ack(1)], in: root, "ack.bin")
    let script = #"next; /bin/cat "$0/ack.bin"; /bin/cat > /dev/null"#
    let replacement = try startSleeper()
    defer { replacement.stop(graceful: false) }
    // The replacement is a readable live child of this process with RSS to report.
    let replacementIdentity = try #require(MootAIMemoryProbe.identity(ofChild: replacement.process.processIdentifier,
                                                                      holdingPeersOf: replacement.parentPipeFDs))
    try #require(MootAIMemoryProbe.residentBytes(of: replacementIdentity) != nil)

    let control = try child(script, in: root)
    let controlBackend = try await control.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    #expect(await controlBackend.observedMemory(now: Date()).workerBytes != nil)
    await controlBackend.unload()

    let substituted = try child(script, in: root)
    let replacementPID = replacement.process.processIdentifier
    let model = substituted.modelChild(creating: "p")
    await model.setCandidateProcessID { _ in replacementPID }
    let backend = try await substituted.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    #expect(await substituted.childLaunches() == 1)
    #expect(await backend.observedMemory(now: Date()).workerBytes == nil,
            "the replacement's resident bytes were reported as the launched child's")
    #expect(model.memory.residentBytes() == nil)
    await backend.unload()
}

/// A reused pid names another process, with another start time, so the identity
/// of the old process reads nothing.
@Test("the probe reads nothing for an identity whose start time is not the process's")
func theProbeReadsNothingForAReusedPID() async throws {
    let sleeping = try startSleeper()
    defer { sleeping.stop(graceful: false) }
    let identity = try #require(MootAIMemoryProbe.identity(ofChild: sleeping.process.processIdentifier,
                                                       holdingPeersOf: sleeping.parentPipeFDs))
    let reused = MootAIMemoryProbe.Identity(pid: identity.pid, startSeconds: identity.startSeconds,
                                            startMicroseconds: identity.startMicroseconds &+ 1)
    #expect(MootAIMemoryProbe.residentBytes(of: reused) == nil)
    #expect(MootAIMemoryProbe.residentBytes(of: identity) != nil)
    sleeping.stop(graceful: false)
}

/// Once a child is killed and reaped its pid no longer names it, so its identity reads nothing.
@Test("the probe reads nothing for a child that has been killed and reaped")
func theProbeReadsNothingOnceTheChildIsReaped() async throws {
    let sleeping = try startSleeper()
    defer { sleeping.stop(graceful: false) }
    let identity = try #require(MootAIMemoryProbe.identity(ofChild: sleeping.process.processIdentifier,
                                                       holdingPeersOf: sleeping.parentPipeFDs))
    #expect(MootAIMemoryProbe.residentBytes(of: identity) != nil)
    sleeping.stop(graceful: false)
    #expect(MootAIMemoryProbe.residentBytes(of: identity) == nil)
}

/// The test process is not its own child, so it has no child identity. Two real
/// distinct pipe ends reach the parent check: this process holds both ends of
/// each pipe, so every later check (peers, handles) would pass and only the
/// parent-identity check can reject.
@Test("the probe names no child for the test process")
func theProbeNamesNoChildForThisProcess() {
    let first = Pipe()
    let second = Pipe()
    let ends = [first.fileHandleForReading.fileDescriptor, second.fileHandleForWriting.fileDescriptor]
    #expect(Set(ends).count == 2)
    withExtendedLifetime((first, second)) {
        #expect(MootAIMemoryProbe.identity(ofChild: getpid(), holdingPeersOf: ends) == nil)
    }
}

/// Owners are reported in registration order, and only the first gets the
/// child's bytes. An owner added twice is one owner; removing the first hands
/// the bytes to the next; detaching ends the report to every owner.
@Test("the attached child is reported to the first owner only, and to no one once detached")
func theProbeReportsTheChildToTheFirstOwnerOnly() async throws {
    let sleeping = try startSleeper()
    defer { sleeping.stop(graceful: false) }
    let identity = try #require(MootAIMemoryProbe.identity(ofChild: sleeping.process.processIdentifier,
                                                       holdingPeersOf: sleeping.parentPipeFDs))
    let probe = MootAIMemoryProbe()
    #expect(probe.residentBytes() == nil)
    probe.attach(identity)
    #expect(probe.residentBytes() != nil)
    probe.addOwner("a")
    probe.addOwner("b")
    probe.addOwner("a")
    #expect(probe.residentBytes(owner: "a") != nil)
    #expect(probe.residentBytes(owner: "b") == nil)
    probe.removeOwner("a")
    #expect(probe.residentBytes(owner: "a") == nil)
    #expect(probe.residentBytes(owner: "b") != nil)
    probe.detach()
    #expect(probe.residentBytes(owner: "b") == nil)
    #expect(probe.residentBytes() == nil)
    sleeping.stop(graceful: false)
}
}
#endif
