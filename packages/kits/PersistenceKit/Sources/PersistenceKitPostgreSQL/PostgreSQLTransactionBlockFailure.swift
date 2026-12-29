struct PostgreSQLTransactionBlockFailure: Error {
    let underlying: any Error
}
