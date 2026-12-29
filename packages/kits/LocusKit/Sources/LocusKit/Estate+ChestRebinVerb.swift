// Estate+ChestRebinVerb.swift
//
// The audit verb a room re-bin records (ADR-026 D4).

public extension Estate {

    /// The audit verb of a room re-bin: one estate-anchored event per re-bin
    /// (row id = the room node), never one per moved drawer. Moves within a
    /// room are placement, not content or state change (ADR-026 D4).
    static let chestRebinVerb = "chestRebin"
}
