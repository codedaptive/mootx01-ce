/// A table or index name quoted by hand for the test's own SQL. The setup does
/// not use the identifier quoter under test, so a quoter bug cannot hide here.
public func handQuoted(_ name: String) -> String {
    "\"" + name.replacingOccurrences(of: "\"", with: "\"\"") + "\""
}
