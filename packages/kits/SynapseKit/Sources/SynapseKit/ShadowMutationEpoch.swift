// ShadowMutationEpoch.swift
//
// Identity of one building shadow generation, so commit effects credit shadow
// payload bytes only to the build they were written for.

struct ShadowMutationEpoch: Sendable, Equatable {
    let generation: Int64
    let identity: UInt64
}
