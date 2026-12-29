import Foundation
import PersistenceKit

/// Score one projected storage row (`item_id`, `vector_index`, `payload`) and
/// offer it to `top`. A row with a missing or mistyped column, a vector index
/// outside `UInt32`, or a payload whose dimension is not the probe's is
/// skipped, as is a row of an item `acceptingItemID` rejects (rejected before
/// the payload is touched).
internal func offerFloatScanRow(
    _ top: inout FloatScanTopK,
    row: StorageRow,
    probe: UnsafeBufferPointer<Float>,
    metric: FloatMetric,
    acceptingItemID: (@Sendable (String) -> Bool)?
) {
    guard case let .text(itemID)? = row["item_id"] else { return }
    if let accepts = acceptingItemID, !accepts(itemID) { return }
    guard case let .int(rawIndex)? = row["vector_index"],
          let vectorIndex = UInt32(exactly: rawIndex),
          case let .blob(data)? = row["payload"],
          data.count / 4 == probe.count else { return }
    data.withUnsafeBytes { bytes in
        let distance = floatScanDistance(probe: probe, bytes: bytes, metric: metric)
        top.offer(distance: distance, payload: bytes, itemID: itemID, vectorIndex: vectorIndex)
    }
}
