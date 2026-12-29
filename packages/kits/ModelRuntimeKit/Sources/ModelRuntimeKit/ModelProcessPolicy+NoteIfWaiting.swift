import Foundation

extension ModelProcessPolicy {
    @discardableResult
    public static func noteIfWaiting(rule: EngineRefusalRule, noteRefusal: () -> Void) -> Bool {
        guard rule == .wait else { return false }
        noteRefusal()
        return true
    }
}
