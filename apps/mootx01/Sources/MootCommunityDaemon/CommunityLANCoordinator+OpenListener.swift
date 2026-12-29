// CommunityLANCoordinator+OpenListener.swift
// Binds the non-blocking LAN listener and opens its wake pipe.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import LoopbackHTTP
import MootDaemonProvider
import Synchronization

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.LAN")

extension CommunityLANCoordinator {
    /// Binds the listening socket, makes it non-blocking and opens its wake pipe.
    ///
    /// Returns nil when any step fails, after logging the failure and closing the
    /// listener it bound. The loop accepts only after poll() reports the listener
    /// readable, but a connection can be reset before accept() takes it; a
    /// non-blocking accept() then returns EAGAIN instead of blocking the loop where
    /// the wake pipe cannot reach it.
    func openListener() -> (fd: Int32, port: UInt16, wakePipe: LANWakePipe)? {
        let (fd, port): (Int32, UInt16)
        do {
            (fd, port) = try POSIXSocket.listenAnyTCP(port: lanPort, bindAddress: bindAddress)
        } catch {
            log.error("lan_start: socket bind failed: \(error, privacy: .public)")
            return nil
        }
        guard setNonBlocking(fd, true), let wakePipe = LANWakePipe.open() else {
            log.error("lan_start: listener setup failed: errno=\(errno)")
            close(fd)
            return nil
        }
        return (fd, port, wakePipe)
    }
}
