import Foundation

extension ModelReceiptFile {
    public static func name(beside assetName: String) -> String {
        assetName + "." + fileName
    }
}
