// CorpusKitTelemetryCapture.swift
//
// CRITICAL — Global singleton isolation:
//   Intellectus is a process-wide singleton (enabled flag + installed sink).
//   Swift Testing runs suites in PARALLEL by default. Tests that toggle
//   the enabled flag or install a capturing sink will corrupt each other's
//   exact-count assertions unless they are all serialised under one lock.
//
//   Storage and fixture construction happen before the lock. Setup that emits
//   (BundleStore.insert, HybridRecall.recall) holds the lock exclusively too: this
//   target holds only capture tests, so no shared holder shares their process.
//   Sink installation, the measured operation and assertions run in an exclusive
//   section; an in-lock defer restores the disabled flag and no-op sink.
//   Every test target uses the same CorpusKitTestSupport lock when they share a process.
//   GlobalTestLock is an actor-based async mutex (see GlobalTestLock.swift);
//   it avoids the reentrancy trap of a plain actor `run(body:)` wrapper.
//
//   Every suite in this target (in every file of the target) is
//   nested in the serialized parent suite `CorpusKitTelemetryCapture`, declared
//   below, so the target's capture tests run one at a time instead of queueing
//   on the lock. GlobalTestLock still keeps them apart from functional tests
//   when one `swift test` process runs every target.
//
//   Lower-layer kits (SynapseKit, SubstrateKernel via EngramLib) emit their
//   own metrics when monitoring is enabled. Count assertions filter to the
//   corpuskit.* namespace to avoid counting those emissions.

import Foundation
import Synchronization
import CorpusKitTestSupport
import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import IntellectusLib
import SynapseKit

// MARK: - Serialized parent suite

/// The parent of every suite in this target. A process has one Intellectus
/// sink and one enabled flag, so the capture tests run one at a time under
/// `.serialized` instead of queueing on GlobalTestLock's exclusive section.
/// Each suite joins it through `extension CorpusKitTelemetryCapture`.
@Suite(.serialized) struct CorpusKitTelemetryCapture {}
