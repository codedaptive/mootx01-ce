// ChangeOrigin.swift
//
// Where a write that produced a TableChange came from.

import Foundation

/// The origin of a write that produced a `TableChange`.
///
/// - `local`: a caller-initiated write (default for every ordinary write path).
///   ConvergenceKit's outbound observer records these for replication.
/// - `syncApply`: a write issued by `applyInbound` inside ConvergenceKit.
///   ConvergenceKit's outbound observer **discards** these to prevent the
///   inbound→outbox→push→remote echo loop (invariant I-10).
///
/// PersistenceKit stamps this field at write time and carries it transparently.
/// All existing construction sites receive `origin: .local` by default.
public enum ChangeOrigin: Sendable, Hashable {
    /// A caller-initiated write. Recorded for outbound replication.
    case local
    /// A write issued by `applyInbound`. Discarded by the outbound observer.
    case syncApply
}
