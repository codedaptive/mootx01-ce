// SocketError.swift
//
// The structured error the POSIXSocket calls throw.

/// Structured socket error (project error-handling rule: enums, not optionals).
public enum SocketError: Error, Sendable, Equatable {
    /// A named syscall failed with this errno.
    case syscall(String, Int32)
    /// The UDS path did not fit the fixed `sun_path` buffer.
    case pathTooLong
}
