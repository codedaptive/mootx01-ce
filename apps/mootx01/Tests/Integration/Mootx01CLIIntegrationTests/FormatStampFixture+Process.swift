// FormatStampFixture+Process.swift
//
// FormatStampFixture's process-level bindings: the subject rider switch, standard input at
// end-of-file, a held loopback port, and the error a call throws.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension FormatStampFixture {

    /// Run `body` with the subject rider switched off, so the success path registers no
    /// on-device model producer on the test machine. The variable is bound for `body`'s
    /// task tree (`Mootx01Environment.override`, over the caller's environment), never
    /// set on the process.
    static func withSubjectRiderOff<T>(_ body: () async throws -> T) async rethrows -> T {
        var variables = Mootx01Environment.current
        variables["MOOTX01_SUBJECT_RIDER"] = "0"
        return try await Mootx01Environment.$override.withValue(variables) { try await body() }
    }

    /// Run `body` with standard input at end-of-file. A stdio serve that gets past its
    /// checks reads stdin until EOF and returns, so the run ends at once. Descriptor 0 is
    /// the process's, so callers take turns (`StandardInputTurn`): one at a time points it
    /// at /dev/null, and it is restored on every path before the next one's turn.
    static func withStandardInputAtEnd<T>(_ body: () async throws -> T) async throws -> T {
        await StandardInputTurn.shared.take()
        let result: Result<T, any Error>
        do {
            result = .success(try await withStandardInputRedirected(body))
        } catch {
            result = .failure(error)
        }
        await StandardInputTurn.shared.give()
        return try result.get()
    }

    private static func withStandardInputRedirected<T>(_ body: () async throws -> T) async throws -> T {
        let devNull = open("/dev/null", O_RDONLY)
        guard devNull >= 0 else { throw FormatStampFixtureError("cannot open /dev/null") }
        let saved = dup(STDIN_FILENO)
        guard saved >= 0 else {
            close(devNull)
            throw FormatStampFixtureError("cannot save standard input")
        }
        dup2(devNull, STDIN_FILENO)
        defer {
            dup2(saved, STDIN_FILENO)
            close(saved)
            close(devNull)
        }
        return try await body()
    }

    /// Listen on 127.0.0.1:`port` until the returned descriptor is closed. The caller
    /// closes it. Nothing accepts on it; holding the port is the whole point.
    static func holdLoopbackPort(_ port: UInt16) throws -> Int32 {
        let fd = Darwin.socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw FormatStampFixtureError("socket() failed") }
        var address = sockaddr_in()
        address.sin_family = sa_family_t(AF_INET)
        address.sin_port = port.bigEndian
        address.sin_addr = in_addr(s_addr: inet_addr("127.0.0.1"))
        let bound = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.bind(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) == 0
            }
        }
        guard bound, Darwin.listen(fd, 1) == 0 else {
            Darwin.close(fd)
            throw FormatStampFixtureError("cannot hold 127.0.0.1:\(port) for the run")
        }
        return fd
    }

    /// The error `body` throws. Fails the fixture when `body` returns normally.
    static func thrownError(_ body: () throws -> Void) throws -> any Error {
        do {
            try body()
        } catch {
            return error
        }
        throw FormatStampFixtureError("the call was expected to throw and did not")
    }
}

#endif
