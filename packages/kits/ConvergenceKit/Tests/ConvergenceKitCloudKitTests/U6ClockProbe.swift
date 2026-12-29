// U6ClockProbe: a fixed clock that counts its reads.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

final class U6ClockProbe: @unchecked Sendable {
    private let lock = NSLock()
    private let value: UInt64
    private var reads = 0

    init(_ value: UInt64) {
        self.value = value
    }

    func read() -> UInt64 {
        lock.lock()
        reads += 1
        lock.unlock()
        return value
    }

    var readCount: Int {
        lock.lock()
        defer { lock.unlock() }
        return reads
    }
}
