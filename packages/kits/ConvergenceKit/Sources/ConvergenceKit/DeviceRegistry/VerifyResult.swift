// VerifyResult.swift
//
// The outcome type of SlotTable.verify(slot:epoch:).

/// The outcome of `SlotTable.verify(slot:epoch:)`.
public enum VerifyResult: Sendable, Equatable {
    /// The (slot, epoch) pair is still valid in the current registry snapshot.
    /// The device may proceed with normal sync operations.
    case current

    /// The slot's epoch has changed since this device last enrolled.
    /// The slot was evicted and re-claimed by another device while this
    /// device was inactive. The caller raises `SyncError.reenrollRequired`
    /// and the device must claim a fresh slot before applying any records.
    case superseded
}
