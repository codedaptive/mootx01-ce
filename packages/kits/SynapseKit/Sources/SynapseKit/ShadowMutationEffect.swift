// ShadowMutationEffect.swift
//
// One entry of a shadow mutation session's ordered commit-effect log, applied
// to the store's caches only after the transaction commits.

import Foundation

enum ShadowMutationEffect: Sendable {
    case begin(String, ShadowMutationEpoch)
    case inherit(String, ShadowMutationEpoch)
    case payload(model: String, generation: Int64, rowID: UUID, bytes: Int64, epoch: UInt64?)
    case clear(String)
    case publish(String, Int64)
    case abandon(String)
}
