import Foundation

public enum FirstPartyAuthProtocol {

    public static let authorizationHeader = "authorization"

    public static let contentType = "application/json"

    public static let requestMethod = "POST"

    public static func isExactContentType(_ raw: String) -> Bool {
        raw.trimmingCharacters(in: CharacterSet(charactersIn: " \t")).lowercased() == contentType
    }
}
