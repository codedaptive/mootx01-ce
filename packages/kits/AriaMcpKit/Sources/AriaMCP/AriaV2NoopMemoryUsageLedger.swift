// The usage ledger that records nothing (the context's default).

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

public struct AriaV2NoopMemoryUsageLedger: AriaV2MemoryUsageLedger {
    public init() {}
    public func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {}
    public func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {}
}
