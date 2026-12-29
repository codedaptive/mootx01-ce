// The usage-ledger seam the v2 memory operations record surfaced and dereferenced ids through.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

/// This is the only session-state seam needed by the three memory operations.
/// A production implementation can attach the existing recall usage ledger;
/// tests can prove the same calls without constructing a dispatcher.
public protocol AriaV2MemoryUsageLedger: Sendable {
    func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async
    func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async
}
