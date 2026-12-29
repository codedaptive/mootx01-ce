// QueueCheckpointWrite.swift
//
// One write of an atomic QueueCheckpointStore.commit, with its precondition.

import Foundation

/// One write of an atomic `QueueCheckpointStore.commit`.
public struct QueueCheckpointWrite: Sendable, Equatable {
    /// What the row must hold for the commit to apply.
    public enum Precondition: Sendable, Equatable {
        /// No check: the write lands whatever the row holds.
        case none
        /// The row's payload equals this value; `nil` requires the row to be absent.
        case payload(Data?)
    }
    public let id: JobID
    public let stream: StreamID
    public let precondition: Precondition
    /// The row's new payload; `nil` deletes the row.
    public let payload: Data?

    public init(id: JobID, stream: StreamID, precondition: Precondition = .none, payload: Data?) {
        self.id = id; self.stream = stream; self.precondition = precondition; self.payload = payload
    }
}
