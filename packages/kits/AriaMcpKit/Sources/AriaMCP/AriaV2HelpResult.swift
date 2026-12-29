import Foundation
import AriaMCPWire

public enum AriaV2HelpResult: Sendable, Equatable {
    case directory(
        operations: [AriaV2OperationDescriptor],
        directoryRecords: [AriaV2HelpDirectoryRecord]
    )
    case operation(AriaV2OperationDescriptor)
    case intent(intent: String, operations: [AriaV2OperationDescriptor])
}
