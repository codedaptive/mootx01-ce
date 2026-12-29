// ManagerLaneFileError.swift
//
// Why a manager lane file write failed.

/// Why a manager lane file write failed: the system call and its errno.
public struct ManagerLaneFileError: Error, Equatable, Sendable {
    public let call: String
    public let code: Int32
}
