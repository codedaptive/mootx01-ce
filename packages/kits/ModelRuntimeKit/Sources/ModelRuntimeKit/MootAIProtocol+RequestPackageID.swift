import Foundation

extension MootAIProtocol.Request {
    var packageID: String? {
        classifierLoad?.descriptor.packageID ?? classify?.packageID ?? generate?.packageID
            ?? classifierUnload?.packageID
    }
}
