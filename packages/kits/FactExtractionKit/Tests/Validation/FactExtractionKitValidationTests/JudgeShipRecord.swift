import Foundation

/// What a package shipped with: `ship_record.json`'s `lab_figures` and the
/// run-B scores in `run_b_scores.jsonl`. The bound is the number of run-B rows
/// of each kind whose score is within 0.01 of the lab cut: a package that
/// holds the 0.01 reference bar can move only those rows across the cut.
struct JudgeShipRecord {
    struct LabFigures: Decodable {
        let truePassed: Int, falsePassed: Int, cut: Double
        enum CodingKeys: String, CodingKey { case truePassed = "true_passed", falsePassed = "false_passed", cut }
    }
    struct RunBRow: Decodable {
        let rowID: String, kind: String, packageP: Double
        enum CodingKeys: String, CodingKey { case rowID = "row_id", kind, packageP = "package_p" }
    }

    let lab: LabFigures
    let runB: [RunBRow]

    init(labDirectory: URL) throws {
        struct Record: Decodable {
            let labFigures: LabFigures
            enum CodingKeys: String, CodingKey { case labFigures = "lab_figures" }
        }
        lab = try JSONDecoder().decode(Record.self, from: Data(contentsOf: labDirectory.appendingPathComponent("ship_record.json"))).labFigures
        runB = try Data(contentsOf: labDirectory.appendingPathComponent("run_b_scores.jsonl"))
            .split(separator: UInt8(ascii: "\n")).map { try JSONDecoder().decode(RunBRow.self, from: Data($0)) }
    }

    /// Run-B rows of kind `true` within 0.01 of the lab cut.
    var nearTrue: Int { runB.filter { $0.kind == "true" && abs($0.packageP - lab.cut) <= 0.01 }.count }
    /// Run-B rows of any other kind within 0.01 of the lab cut.
    var nearFalse: Int { runB.filter { $0.kind != "true" && abs($0.packageP - lab.cut) <= 0.01 }.count }
}
