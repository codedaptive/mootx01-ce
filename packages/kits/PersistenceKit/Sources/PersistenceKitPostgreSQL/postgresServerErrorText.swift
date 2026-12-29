func postgresServerErrorText(sqlState: String, message: String) -> String {
    if sqlState.hasPrefix("22") || sqlState.hasPrefix("23") {
        return "SQLSTATE \(sqlState) (message withheld: it can quote row values)"
    }
    return message
}
