// ListenUnixOrderTests.swift
//
// Pins bind -> chmod 0600 -> listen (LOOPBACKHTTP_SPEC §4 / I-7).
// The fake replaces the syscalls, so no socket is created.

import Testing
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private enum Event: Equatable {
    case unlink(String)
    case socket
    case bind(Int32)
    case chmod(String, mode_t)
    case listen(Int32, Int32)
    case close(Int32)
    case step(UnixListenStep)
}

private final class Recorder {
    var events: [Event] = []
    var socketError: Int32 = 0
    var bindError: Int32 = 0
    var chmodError: Int32 = 0
    var listenError: Int32 = 0

    var ops: UnixListenOps {
        UnixListenOps(
            unlink: { self.events.append(.unlink($0)) },
            socket: {
                self.events.append(.socket)
                return self.socketError == 0 ? (fd: 7, error: 0) : (fd: -1, error: self.socketError)
            },
            bind: { fd in
                self.events.append(.bind(fd))
                return self.bindError
            },
            chmod: { path, mode in
                self.events.append(.chmod(path, mode))
                return self.chmodError
            },
            listen: { fd, backlog in
                self.events.append(.listen(fd, backlog))
                return self.listenError
            },
            close: { self.events.append(.close($0)) }
        )
    }

    func record(_ step: UnixListenStep) {
        events.append(.step(step))
    }
}

@Suite("listenUnix syscall and step ordering")
struct ListenUnixOrderTests {
    private let path = "/tmp/lbh-order.sock"

    @Test("success binds, sets owner-only mode, then listens")
    func successOrdersOperationsAndSteps() throws {
        let recorder = Recorder()
        let fd = try POSIXSocket.listenUnix(path: path, ops: recorder.ops, onStep: recorder.record)
        #expect(fd == 7)
        #expect(recorder.events == [
            .unlink(path), .socket, .bind(7), .step(.bound), .chmod(path, 0o600),
            .step(.ownerOnly), .listen(7, 16), .step(.listening)
        ])
    }

    @Test("chmod failure closes and unlinks without listening")
    func chmodFailureClosesAndUnlinks() {
        let recorder = Recorder()
        recorder.chmodError = EPERM
        #expect(throws: SocketError.syscall("chmod", EPERM)) {
            try POSIXSocket.listenUnix(path: path, ops: recorder.ops, onStep: recorder.record)
        }
        #expect(recorder.events == [
            .unlink(path), .socket, .bind(7), .step(.bound), .chmod(path, 0o600),
            .close(7), .unlink(path)
        ])
    }

    @Test("listen failure closes and unlinks after owner-only mode")
    func listenFailureClosesAndUnlinks() {
        let recorder = Recorder()
        recorder.listenError = EADDRINUSE
        #expect(throws: SocketError.syscall("listen", EADDRINUSE)) {
            try POSIXSocket.listenUnix(path: path, ops: recorder.ops, onStep: recorder.record)
        }
        #expect(recorder.events == [
            .unlink(path), .socket, .bind(7), .step(.bound), .chmod(path, 0o600),
            .step(.ownerOnly), .listen(7, 16), .close(7), .unlink(path)
        ])
    }

    @Test("bind failure closes without unlinking again")
    func bindFailureClosesWithoutUnlinkingAgain() {
        let recorder = Recorder()
        recorder.bindError = EACCES
        #expect(throws: SocketError.syscall("bind", EACCES)) {
            try POSIXSocket.listenUnix(path: path, ops: recorder.ops, onStep: recorder.record)
        }
        #expect(recorder.events == [.unlink(path), .socket, .bind(7), .close(7)])
    }

    @Test("socket failure stops after stale-path removal")
    func socketFailureStopsAfterUnlink() {
        let recorder = Recorder()
        recorder.socketError = EMFILE
        #expect(throws: SocketError.syscall("socket", EMFILE)) {
            try POSIXSocket.listenUnix(path: path, ops: recorder.ops, onStep: recorder.record)
        }
        #expect(recorder.events == [.unlink(path), .socket])
    }

    @Test("oversized path closes the socket before binding")
    func oversizedPathClosesBeforeBind() {
        let path = "/tmp/" + String(repeating: "x", count: 200)
        let recorder = Recorder()
        #expect(throws: SocketError.pathTooLong) {
            try POSIXSocket.listenUnix(path: path, ops: recorder.ops, onStep: recorder.record)
        }
        #expect(recorder.events == [.unlink(path), .socket, .close(7)])
    }
}
