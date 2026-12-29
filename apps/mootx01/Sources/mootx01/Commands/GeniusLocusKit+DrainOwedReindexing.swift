// GeniusLocusKit+DrainOwedReindexing.swift
//
// GeniusLocusKit's own `encodeUnqueuedOwed(_:)` and
// `reindexMissing(handle:now:retrainTail:among:drainWaitBudget:)` are the
// drain sweep's operations, with `EstateHandle` as the handle.

import GeniusLocusKit

extension GeniusLocusKit: DrainOwedReindexing {}
