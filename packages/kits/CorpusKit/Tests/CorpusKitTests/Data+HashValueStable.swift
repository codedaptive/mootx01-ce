// Data digest for BulkReembedTests' derived-row comparison.

import Foundation

extension Data {
    /// A process-stable digest of the bytes (FNV-1a), so equal payloads compare equal.
    var hashValueStable: UInt64 {
        var h: UInt64 = 0xcbf29ce484222325
        for byte in self { h = (h ^ UInt64(byte)) &* 0x100000001b3 }
        return h
    }
}
