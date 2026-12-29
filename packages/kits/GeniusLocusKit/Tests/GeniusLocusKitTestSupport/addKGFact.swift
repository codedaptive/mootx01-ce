import Foundation
import GeniusLocusKit
import LocusKit

@discardableResult
public func addKGFact(
    _ kit: GeniusLocusKit, _ handle: EstateHandle,
    subject: String = "SigTestSubject", now: Date = Date(timeIntervalSince1970: 1_750_000_000)
) async throws -> KGFact {
    try await kit.captureKGFact(handle, subject: subject, predicate: "is", object: "SigTestObject", now: now)
}
