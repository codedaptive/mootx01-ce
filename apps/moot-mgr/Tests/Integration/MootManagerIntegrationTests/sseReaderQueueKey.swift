// sseReaderQueueKey.swift
//
// Part of the SSE live-tail reader contract (SSETestClient.swift).

import Dispatch

/// Key set on each reader's dedicated queue. `DispatchQueue.getSpecific` returns
/// a value only inside a block that runs on that queue, so a non-nil value proves
/// the worker ran there. Swift's cooperative pool never carries it.
nonisolated(unsafe) let sseReaderQueueKey = DispatchSpecificKey<SSEReaderQueueMarker>()
