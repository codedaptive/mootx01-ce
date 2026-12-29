import CorpusKit
import Foundation
import Testing
import GeniusLocusKit

public func fileIndexedDrainDrawers(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ range: Range<Int>,
                                    rooms: Int, now: Date) async throws {
    let drawers = try await kit.captureBatch(handle, range.map { drainDrawerFrame($0, rooms: rooms) }, now: now)
    let corpus = try #require(await kit.corpusKits[handle])
    for drawer in drawers {
        try #require(try await corpus.indexContentStructural(id: drawer.id, now: now))
    }
    try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(120))
}
