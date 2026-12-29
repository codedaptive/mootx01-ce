// HTTPServer+ServeAcceptLoop.swift

import Foundation
import MootProductIdentity
import ServingLib
import Synchronization

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPServer {
    /// Runs the accept loop for `run()` and `serve(withFD:)` on a dedicated thread
    /// until the calling Task is cancelled, then stops it and waits for it.
    ///
    /// The listen fd is set non-blocking so an `accept()` after a readable `poll`
    /// never blocks. If that `fcntl` fails, one stderr line says so and the accept
    /// thread accepts nothing: it only waits for the stop, so a cancel still ends
    /// it and this function still returns. If `pipe(2)` fails there is no wake
    /// pipe: the accept thread polls with a 100 ms timeout and sees the stop flag
    /// within one timeout. Either way the accept thread stays the listen fd's
    /// only closer. The wake pipe's ends are closed here, after the accept thread
    /// has exited.
    func serveAcceptLoop(listenFD: Int32) async {
        let dispatcher = self.dispatcher
        let estateHosts = self.estateHosts
        let estateKit = self.estateKit
        let maxBody = self.maxBodyBytes
        let reader = self.topologyReader
        let gate = self.concurrencyGate
        let sseGate = self.sseConcurrencyGate
        let firstParty = self.firstPartyAuth
        let applicationService = self.applicationService
        let managerSetupWindowOpener = self.managerSetupWindowOpener
        let accepted: @Sendable (Int32) -> Void = { cfd in
            // Phase 1 (accept thread, NON-BLOCKING): check whether this
            // connection fits within the gate's depth limit. tryEnqueue()
            // only increments a counter — it never waits on the semaphore,
            // so the accept loop is always free to keep accepting fds.
            //
            // This is the correct place to count overflow: because we accept
            // unconditionally and then probe the gate, we always have the fd
            // in hand when we decide to shed, and the 503 + close is immediate
            // rather than silently pushed into the OS TCP backlog.
            if !gate.tryEnqueue() {
                // Queue depth exceeded — shed inline on the accept thread.
                _ = globalShedCounter.add(1, ordering: .relaxed)
                shedResponse().send(fd: cfd)
                close(cfd)
                return
            }

            // Phase 2 (inside the spawned Task): waitForSlot() is the
            // semaphore wait — it blocks until one of the maxConcurrent
            // slots is free, but it runs on the cooperative pool, not on
            // the accept thread. The accept loop is already back at the
            // top waiting for the next fd.
            Task {
                await HTTPServer.serve(
                    cfd,
                    dispatcher: dispatcher,
                    maxBodyBytes: maxBody,
                    topologyReader: reader,
                    gate: gate,
                    sseGate: sseGate,
                    firstPartyAuth: firstParty,
                    applicationService: applicationService,
                    estateHosts: estateHosts,
                    estateKit: estateKit,
                    managerSetupWindowOpener: managerSetupWindowOpener
                )
            }
        }
        let listenNonBlocking = HTTPServer.setNonBlocking(listenFD, true)
        if !listenNonBlocking {
            Logging.stderr.log("ARIA_MCP HTTP listener fd \(listenFD) could not be made non-blocking; connections will not be accepted")
        }
        let wake = HTTPServer.makeWakePipe()
        // Set by the cancelling side before it writes to the wake pipe; the accept
        // thread reads it at the top of each iteration and after each poll.
        let stopFlag = Atomic<Bool>(false)
        // Signalled once by the accept thread after it has closed the listen fd.
        let threadDone = DispatchSemaphore(value: 0)
        // Test hooks for this loop; `nil` in production.
        let probe = self.acceptLoopProbe
        let thread = Thread {
            HTTPServer.acceptLoop(
                listenFD: listenFD, listenNonBlocking: listenNonBlocking,
                wakeFD: wake?.read ?? -1, stopFlag: stopFlag, probe: probe, accepted: accepted
            )
            close(listenFD)
            threadDone.signal()
        }
        thread.name = MootProductIdentity.Queues.ariaHTTPAccept
        thread.start()
        // Park this async function until the task is cancelled (process shutdown).
        // A cancellable sleep loop avoids leaked continuations that the Swift
        // runtime flags as "continuation misuse." Task.sleep throws on cancel,
        // which exits the loop.
        while !Task.isCancelled {
            do { try await Task.sleep(nanoseconds: 3_600_000_000_000) }  // 1h, re-armed
            catch { break }
        }
        // Cooperative shutdown: publish the stop flag, then wake the accept
        // thread's poll with one byte on the pipe. The listen fd is left to the
        // accept thread, which closes it once its loop has exited.
        stopFlag.store(true, ordering: .releasing)
        if let wake {
            var byte: UInt8 = 1
            _ = write(wake.write, &byte, 1)
        }
        probe?.stopIssued()
        // Wait for the accept thread to stop before returning. Bridging the
        // blocking DispatchSemaphore.wait() through DispatchQueue.global() keeps
        // the cooperative executor thread free during the wait.
        await withCheckedContinuation { (cont: CheckedContinuation<Void, Never>) in
            DispatchQueue.global(qos: .utility).async {
                threadDone.wait()
                cont.resume()
            }
        }
        if let wake {
            close(wake.read)
            close(wake.write)
        }
    }
}
