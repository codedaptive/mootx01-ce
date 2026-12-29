// ServeInMemoryGateTests.swift — source-shape guard for the in-memory serve gate.
//
// `--in-memory` must not write an `estate.pid` file and must not spawn a
// dreamer or mount the dreaming queue. The gate is `onDisk` (computed as
// `!inMemory && estate.backend == .sqlite`) and must be ANDed into every
// site that writes, removes, or checks the PID file and every dreamer spawn.
//
// These tests inspect the source text of ServeCommand.swift directly because
// the test target cannot import the executable target. A mutation that drops
// the `!inMemory` term from `onDisk` would remove the gate on all dependent
// sites and these tests would fail, catching the regression before it ships.

import Testing
import Foundation

@Suite("ServeCommand in-memory gate (source shape)")
struct ServeInMemoryGateTests {

    /// `onDisk` must be computed as `!inMemory && estate.backend == .sqlite`.
    /// Dropping `!inMemory` would allow in-memory serves to write pid files
    /// and spawn dreamers.
    @Test func onDiskIncludesInMemoryTerm() throws {
        let lines = try serveCommandSource()
        let found = lines.contains { $0.contains("!inMemory && estate.backend == .sqlite") }
        #expect(found, "ServeCommand.swift must compute `onDisk` as `!inMemory && estate.backend == .sqlite`")
    }

    /// Every `estate.pid` write and removal must be gated on `onDisk` so that
    /// in-memory serves never touch the filesystem estate directory.
    @Test func pidWriteAndRemoveGatedOnOnDisk() throws {
        let lines = try serveCommandSource()
        let writes = lines.enumerated().filter {
            $0.element.contains("ResidentMarker.current(port:") && $0.element.contains(".write(to: pidURL)")
        }
        try #require(!writes.isEmpty, "the ResidentMarker PID write anchor must exist")
        for (index, line) in writes {
            // The ResidentMarker write is inside `if let residentPort, onDisk {`;
            // look back 10 lines to find that guard.
            let window = lines[max(0, index - 10)..<index].joined(separator: "\n")
            let gated = window.contains("onDisk") || line.contains("onDisk")
            #expect(gated, "pidURL write at line \(index + 1) is not gated on onDisk")
        }
        // Guard `removeItem(at: pidURL)` calls that are NOT part of the stale-pid
        // cleanup (which is inside a guard that already has onDisk). Look back 12
        // lines to cover both the defer cleanup and the stale-pid branch.
        for (index, line) in lines.enumerated()
        where line.contains("removeItem(at: pidURL)") && !line.hasPrefix("//") {
            let window = lines[max(0, index - 12)..<index].joined(separator: "\n")
            let gated = window.contains("onDisk") || line.contains("onDisk")
            #expect(gated, "pidURL removal at line \(index + 1) is not gated on onDisk")
        }
    }

    /// The dreaming queue must only be mounted when `onDisk`. An in-memory estate
    /// has no queue.sqlite to mount.
    @Test func dreamingQueueMountGatedOnOnDisk() throws {
        let source = try serveCommandSource()
        // Match only actual call sites, not comments referencing the function name.
        for (index, line) in source.enumerated()
        where line.contains("kit.mountDreamingQueue") {
            let window = source[max(0, index - 2)..<index].joined(separator: "\n")
            let gated = window.contains("onDisk") || line.contains("onDisk")
            #expect(gated, "mountDreamingQueue at line \(index + 1) is not gated on onDisk")
        }
    }

}
