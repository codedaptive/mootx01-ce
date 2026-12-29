/// True when `name` has the shape of a backup record's staging temp:
/// `.<record>.<16 lowercase hex>.tmp`. The leading dot keeps the temp out of the
/// record-name space, which is 16 hex digits with no dot.
public func isRecordTemp(_ name: String, record: String) -> Bool {
    guard name.hasPrefix(".\(record)."), name.hasSuffix(".tmp") else { return false }
    let random = name.dropFirst(record.count + 2).dropLast(".tmp".count)
    return random.count == 16 && random.allSatisfy { "0123456789abcdef".contains($0) }
}
