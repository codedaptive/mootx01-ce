/// One column of a result row, typed so that the integer 1 and the text "1"
/// are different values to the test. A rowid that comes back as text would
/// otherwise pass a comparison it should fail.
public enum RowidCell: Equatable {
    case int(Int64)
    case real(Double)
    case text(String)
    case blob([UInt8])
    case null
}
