func topicBasisNeedsRebuild(_ stored: [TopicMember], live: [TopicLiveMember]) -> Bool {
    let rows = Dictionary(live.map { ($0.id, $0) }, uniquingKeysWith: { _, last in last })
    let drifted = stored.contains { member in
        guard let row = rows[member.id], let state = member.state, let tier = member.tier else { return true }
        if row.chestID != member.chestID || row.state != state || row.tier != tier { return true }
        if let revision = row.revision, revision != member.revision { return true }
        if let digest = row.digest, digest != member.digest { return true }
        return false
    }
    if drifted { return true }
    let storedIDs = Set(stored.map(\.id))
    let added = rows.keys.filter { !storedIDs.contains($0) }.count
    return added * 10 >= max(1, stored.count)
}
