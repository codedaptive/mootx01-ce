import GeniusLocusKit

struct FactExtractionStartupReport: Equatable, Sendable {
    let setting: EstatePreferenceValue
    let line: String?

    init(master: EstatePreferenceValue) {
        setting = master
        line = master == .off ? "AriaResident: fact extraction off" : nil
    }

    init(masterReadFailure reason: String) {
        setting = .off
        line = "AriaResident: fact extraction master read failed (\(reason)); fact extraction off"
    }

    var masterOn: Bool { setting != .off }

    func standingField(extractorBuilt: Bool) -> String {
        "factExtraction=\(masterOn ? "on" : "off") extractor=\(extractorBuilt ? "built" : "none")"
    }
}
