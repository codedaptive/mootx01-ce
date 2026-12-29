// CommunityLANCoordinator+Start.swift
// The lan_start endpoint: authority, bind, token and the accept thread.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import LoopbackHTTP
import Synchronization
import ServingLib

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.LAN")

extension CommunityLANCoordinator {
    // MARK: - Endpoint: moot_community_lan_start

    /// Start LAN serving.
    ///
    /// Preconditions checked in order:
    ///   1. Authority granted (from authorityCheck closure) — else denied{lan-authority-missing}.
    ///   2. Wait for the exit of any accept loop whose stop() is still awaiting it.
    ///   3. Not already active — if already active, return the current state as started.
    ///   4. Bind a non-blocking listener and open its wake pipe — else failed{lan-network-unavailable}.
    ///   5. Mint bearer token.
    ///
    /// On success, an accept loop begins accepting connections on a dedicated
    /// Thread and serves each on a Thread of its own, under the read and write
    /// deadlines `ioDeadlineSeconds`. Their blocking poll, read and write calls never
    /// occupy a cooperative-pool thread, and they are not delayed when the pool is
    /// saturated.
    public func start() async -> JSONValue {
        // 1. Authority check.
        guard authorityCheck() else {
            log.info("lan_start: denied — authority not granted")
            return LANStartOutcome.denied(reason: "lan-authority-missing").toJSONValue()
        }

        // 2. Wait out every stop() still awaiting its loop's exit: until that thread closes
        //    the old listener, it holds the port, and a fixed port would make
        //    this bind fail with EADDRINUSE. The list is read again after each await: other
        //    actor calls run meanwhile and can add to it. Sequential callers find it empty
        //    and do not suspend.
        while let pending = pendingExits.first {
            await pending.wait()
            pendingExits.removeAll { $0 === pending }
        }

        // 3. Already active? Return the current endpoint. Checked after step 2's await,
        //    since another start() can have run meanwhile.
        if case let .active(port, credential, _, _, _, _) = servingState {
            let auth = credential.isValid(at: Date()) ? LANAuthentication.valid : .expired
            let endpoint = "http://\(bindAddress):\(port)"
            log.info("lan_start: already active on \(endpoint, privacy: .public)")
            return LANStartOutcome.started(endpoint: endpoint, authentication: auth).toJSONValue()
        }

        // 4. Bind the listener and open its wake pipe.
        guard let listener = openListener() else {
            return LANStartOutcome.failed(reason: "lan-network-unavailable").toJSONValue()
        }

        // 5. Mint bearer token.
        let token = UUID().uuidString
        let expiresAt = Date().addingTimeInterval(tokenValiditySeconds)
        let credential = LANCredential(token: token, expiresAt: expiresAt)

        // 6. Start the accept loop on a dedicated Thread.
        //
        // The loop captures the listening fd, which it alone uses and closes on its way out;
        // the read end of the wake pipe lan_stop writes to; the credential (token and
        // expiry); the ledger URL its connections read for eligibility at request time; the read and
        // write deadline each connection gets; the stop flag lan_stop raises; and the exit
        // latch lan_stop awaits. The thread signals the latch in a `defer`, after
        // runAcceptLoop has closed the listener and its in-flight connections have
        // finished, so every way out of the loop releases stop().
        //
        // A Thread rather than a Task: the loop makes blocking POSIX calls, and a Task
        // would hold a cooperative-pool thread for its whole life and, under load, wait
        // for one before accepting at all.
        //
        // Actor isolation is NOT re-entered in the loop or its connection threads — they are
        // deliberately off-actor (they can't call `self.computeEligibilityCounts()`
        // without hopping back to the actor). Instead the connection threads read the ledger
        // file directly. This is safe because the ledger file is written atomically
        // (write to .tmp, then rename) by CommunityCaptureCoordinator, so there
        // is no torn-read risk for those reads or for the actor's policy() read.
        let stopFlag = LANAcceptStopFlag()
        let loopExit = LANAcceptLoopExit()
        let thread = Thread { [
            listenFD = listener.fd,
            wakeFD = listener.wakePipe.readFD,
            credential,
            ledgerURL,
            ioDeadlineSeconds,
            accepting = _testAcceptingSignal
        ] in
            defer { loopExit.signal() }
            Self.runAcceptLoop(
                listenFD: listenFD,
                wakeFD: wakeFD,
                credential: credential,
                ledgerURL: ledgerURL,
                ioDeadlineSeconds: ioDeadlineSeconds,
                stopFlag: stopFlag,
                accepting: accepting
            )
        }
        // No MootProductIdentity.Queues constant names this loop (lanDiscovery and
        // lanBrowser are the Bonjour queues), so the name is spelled under the product root.
        thread.name = "\(MootProductIdentity.productRoot).community.lan.accept"
        thread.start()

        let endpoint = "http://\(bindAddress):\(listener.port)"
        log.info("lan_start: bound to \(endpoint, privacy: .public) token=\(token.prefix(8), privacy: .public)...")

        servingState = .active(
            port: listener.port,
            credential: credential,
            thread: thread,
            stopFlag: stopFlag,
            loopExit: loopExit,
            wakePipe: listener.wakePipe
        )
        return LANStartOutcome.started(endpoint: endpoint, authentication: .valid).toJSONValue()
    }
}
