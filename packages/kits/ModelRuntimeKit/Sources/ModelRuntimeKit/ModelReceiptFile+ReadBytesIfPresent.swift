import Foundation

extension ModelReceiptFile {
    public static func readBytesIfPresent(at url: URL) throws -> Data? {
        switch read(at: url) {
        case .success(let data): data
        case .failure(.absent): nil
        case .failure(.refused(let refusal)): throw refusal
        }
    }
}
