// POSIXSocket.swift
//
// Thin POSIX-socket helpers for TCP listeners (loopback, or a caller-chosen
// address) and UDS control channels.
// NO external packages — these wrap the system C socket API (libc / Darwin),
// which is the zero-dependency path the kit rules require.
//
// WHY NOT Network.framework: NWListener cannot bind a *listening* server socket
// in the command-line build environment used here (it returns POSIXErrorCode 22
// / EINVAL, even for an unrestricted TCP listener, a non-app-bundle
// constraint). The security requirements do not depend on the
// mechanism, so the listeners use POSIX sockets. The security boundary
// (loopback-only TCP bind, LOOPBACKHTTP_SPEC §10 I-1; UDS file mode 0600
// before listen, LOOPBACKHTTP_SPEC §10 I-7) is enforced in the listener files more directly,
// because the bind address and file mode are set explicitly there.
//
// The MOOTx01 daemons share this one audited socket implementation. Loopback-pinned
// TCP is the default; `listenAnyTCP` is the explicit exception.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Minimal blocking-socket helpers shared by TCP read-API listeners and UDS
/// control listeners. All calls block. Run them on a dedicated `Thread`, never on
/// the Swift concurrency cooperative pool; `Task.detached` still runs on that pool.
public enum POSIXSocket {}
