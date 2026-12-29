// ManagerLaneListener+Launch.swift
// Binds the manager lane listener, writes its port file and starts the accept thread.

import Foundation
import LoopbackHTTP
import MootDaemonProvider
import MootProductIdentity
import Synchronization
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension ManagerLaneListener {
    func launch() throws -> Running {
        let (listenFD, port) = try POSIXSocket.listenLoopbackTCP(port: 0)
        var ends: [Int32] = [-1, -1]
        guard setNonBlocking(listenFD, true), pipe(&ends) == 0 else {
            let failure = ManagerLaneFileError(call: "listener setup", code: errno)
            close(listenFD)
            throw failure
        }
        _ = setNonBlocking(ends[1], true)
        do {
            try ManagerLaneFileWriter.writeAtomically(Data("\(port)\n".utf8), to: portFileURL)
        } catch {
            [listenFD, ends[0], ends[1]].forEach { close($0) }
            throw error
        }
        let state = Running(
            port: port, flags: ManagerLaneLoopFlags(), wakeWriteFD: ends[1], wakeReadFD: ends[0],
            exit: DispatchSemaphore(value: 0))
        let router = self.router
        let admission = self.admission
        let writeDeadlineSeconds = self.writeDeadlineSeconds
        let portFilePath = portFileURL.path
        let thread = Thread {
            let listenerFailed = ManagerLaneSocket.acceptLoop(
                listenFD: listenFD, wakeFD: state.wakeReadFD, flags: state.flags
            ) { fd in
                guard admission.admit() else {
                    ManagerLaneListener.refuseBusy(fd)
                    return
                }
                ManagerLaneListener.serve(ManagerLaneConnection(fd: fd, admission: admission), router: router,
                                          writeDeadlineSeconds: writeDeadlineSeconds)
            }
            close(listenFD)
            // A failed listener takes its port file with it, so moot-mgr never reads a
            // port nothing answers on. The flag is set after the unlink: a start() that
            // sees it writes its own port file after this one is gone.
            // The daemon starts the lane once, so the lane stays down until the daemon
            // restarts; one stderr line says so.
            if listenerFailed {
                unlink(portFilePath)
                state.flags.listenerFailed.store(true, ordering: .releasing)
                FileHandle.standardError.write(Data("manager lane: listener failed; lane down until the daemon restarts\n".utf8))
            }
            state.exit.signal()
        }
        thread.name = "\(MootProductIdentity.productRoot).community.manager-lane.accept"
        thread.start()
        return state
    }
}
