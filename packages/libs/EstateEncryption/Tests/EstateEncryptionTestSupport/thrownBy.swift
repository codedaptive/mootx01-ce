/// The error `body` throws, or nil when it returns. A throw is returned as `any Error` so a test
/// sees whatever was thrown, even a type other than `MigrationError`.
public func thrownBy(_ body: () throws -> Void) -> (any Error)? {
    do {
        try body()
        return nil
    } catch {
        return error
    }
}
