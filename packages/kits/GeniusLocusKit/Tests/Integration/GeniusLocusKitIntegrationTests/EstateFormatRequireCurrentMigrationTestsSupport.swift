import Foundation

struct EstateFiles: Equatable {
    let main: Data?
    let wal: Data?

    init(at url: URL) {
        main = FileManager.default.contents(atPath: url.path)
        wal = FileManager.default.contents(atPath: url.path + "-wal")
    }
}

enum RawFixtureError: Error {
    case sqlite(String)
}

func reserveByte(at url: URL) throws -> UInt8 {
    let data = try Data(contentsOf: url)
    guard data.count > 20 else {
        throw RawFixtureError.sqlite("file is shorter than the header")
    }
    return data[20]
}
