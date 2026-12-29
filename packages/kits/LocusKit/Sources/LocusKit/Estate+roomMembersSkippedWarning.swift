extension Estate {
    static func roomMembersSkippedWarning(_ skipped: Int) -> String? {
        guard skipped > 0 else { return nil }
        return "[roomMembers] skipped \(skipped) undecodable drawer rows"
    }
}
