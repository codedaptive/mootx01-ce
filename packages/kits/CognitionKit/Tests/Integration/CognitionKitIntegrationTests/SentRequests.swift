// SentRequests.swift
//
// The request log of PreciseRecallTraceTests' CK-PR-7 trace-budget run.

import Foundation
import Synchronization
import GeniusLocusKit

/// The GLK recall requests the CK-PR-7 run handed its reads, in order.
final class SentRequests: Sendable {
    let requests = Mutex<[GLKRecallRequest]>([])
}
