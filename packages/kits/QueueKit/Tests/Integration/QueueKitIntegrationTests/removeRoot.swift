import Foundation
import QueueKit

func removeRoot(of kit: QueueKit) {
    if let root = kit.root { try? FileManager.default.removeItem(at: root) }
}
