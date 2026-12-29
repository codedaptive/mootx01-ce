// FieldWrite.swift
//
// A consumer's requested write to one field slot.

/// A consumer's requested change to one field-slot. The consumer
/// supplies only the slots it owns; the gate preserves the rest.
public struct FieldWrite: Sendable {
    public let slot: FieldSlot
    public let value: Int64
    public init(slot: FieldSlot, value: Int64) {
        self.slot = slot
        self.value = value
    }
}
