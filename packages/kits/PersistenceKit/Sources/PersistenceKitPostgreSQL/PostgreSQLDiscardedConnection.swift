package struct PostgreSQLDiscardedConnection: Error {
    package let underlying: any Error

    package init(underlying: any Error) {
        self.underlying = underlying
    }
}
