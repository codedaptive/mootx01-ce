import Foundation
import GeniusLocusKit

actor SignatureRefusalState {
    var quiesced = true
    var reads = 0
    var runs: [SignatureDuty: Int] = [:]

    func read() throws -> String {
        reads += 1
        if quiesced { throw GeniusLocusKitError.estateQuiesced(estateUUID: UUID()) }
        return "fixed-signature"
    }

    func answer() { quiesced = false }
    func record(_ duty: SignatureDuty) { runs[duty, default: 0] += 1 }
    func count(_ duty: SignatureDuty) -> Int { runs[duty, default: 0] }
}
