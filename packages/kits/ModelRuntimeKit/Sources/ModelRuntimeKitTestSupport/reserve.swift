import Foundation
import ModelRuntimeKit

public func reserve(_ owner: String, package: String, bytes: Int64,
                    priority: RuntimePriority = .foreground) -> RuntimeReserveRequest {
    RuntimeReserveRequest(ownerID: owner, packageID: package, priority: priority,
        requestBytes: bytes, deadline: Date(timeIntervalSinceNow: 60))
}
