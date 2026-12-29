import Foundation

public struct ReceiptParity: Equatable, Sendable {
    public let withinBar: Bool?
    public let ownMaxAbs: Double?

    public init(withinBar: Bool?, ownMaxAbs: Double?) {
        self.withinBar = withinBar
        self.ownMaxAbs = ownMaxAbs
    }

    public init(json: Data) throws {
        let receipt = try JSONDecoder().decode(Receipt.self, from: json)
        self.init(withinBar: receipt.parity?.withinBar, ownMaxAbs: receipt.parity?.ownReference?.maxAbs)
    }

    public init(directory: URL) throws {
        let url = directory.appendingPathComponent("package_receipt.json")
        guard FileManager.default.fileExists(atPath: url.path) else {
            self.init(withinBar: nil, ownMaxAbs: nil)
            return
        }
        try self.init(json: Data(contentsOf: url))
    }

    public init(routerExport: Data, member: String, runtime: String, bar: Double) throws {
        let root = try JSONSerialization.jsonObject(with: routerExport)
        let members = (root as? [String: Any])?["members"] as? [String: Any]
        let runtimes = (members?[member] as? [String: Any])?["runtimes"] as? [String: Any]
        let entry = runtimes?[runtime] as? [String: Any]
        guard let gap = entry?["\(runtime)_vs_lab_max_abs_probability"] as? Double else {
            self.init(withinBar: nil, ownMaxAbs: nil)
            return
        }
        self.init(withinBar: !(gap > bar), ownMaxAbs: gap)
    }

    public init(receipt: Data?, routerExport: Data?, member: String, runtime: String, bar: Double) throws {
        if let receipt {
            try self.init(json: receipt)
        } else if let routerExport {
            try self.init(routerExport: routerExport, member: member, runtime: runtime, bar: bar)
        } else {
            self.init(withinBar: nil, ownMaxAbs: nil)
        }
    }

    public init(member directory: URL, bar: Double) throws {
        let export = directory.deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("export.json")
        try self.init(receipt: Self.contents(of: directory.appendingPathComponent("package_receipt.json")),
                      routerExport: Self.contents(of: export), member: directory.lastPathComponent,
                      runtime: directory.deletingLastPathComponent().lastPathComponent, bar: bar)
    }

    private static func contents(of url: URL) throws -> Data? {
        FileManager.default.fileExists(atPath: url.path) ? try Data(contentsOf: url) : nil
    }

    public var report: String {
        "within_bar=\(withinBar.map { "\($0)" } ?? "absent") own_reference_max_abs=\(ownMaxAbs.map { "\($0)" } ?? "absent")"
    }

    private struct Receipt: Decodable {
        struct Parity: Decodable {
            struct OwnReference: Decodable {
                let maxAbs: Double?
                enum CodingKeys: String, CodingKey { case maxAbs = "max_abs" }
            }
            let withinBar: Bool?
            let ownReference: OwnReference?
            enum CodingKeys: String, CodingKey { case withinBar = "within_bar", ownReference = "own_reference" }
        }
        let parity: Parity?
    }
}
