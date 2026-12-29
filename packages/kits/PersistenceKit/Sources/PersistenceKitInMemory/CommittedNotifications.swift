// CommittedNotifications.swift

import Foundation
import PersistenceKit
import SubstrateTypes

/// The notifications an outermost commit took from the buffer, delivered to
/// observers after the commit's synchronous step.
struct CommittedNotifications: Sendable {
    var rows: [TableChange] = []
    var blobs: [BlobChange] = []
}
