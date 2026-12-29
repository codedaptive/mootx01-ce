extension PreferenceOutcomes {
    public static func cappedRecords(_ records: [Record]) -> [Record] {
        guard records.count > NeuronKit.maxPreferenceRooms else { return records }
        return records
            .sorted {
                let sa = saturatingSum($0.endorsements, $0.dismissals)
                let sb = saturatingSum($1.endorsements, $1.dismissals)
                return sa != sb ? sa > sb : $0.label < $1.label
            }
            .prefix(NeuronKit.maxPreferenceRooms)
            .sorted { $0.label < $1.label }
    }

    private static func saturatingSum(_ a: Int, _ b: Int) -> Int {
        let (sum, overflow) = a.addingReportingOverflow(b)
        guard overflow else { return sum }
        return a > 0 ? Int.max : Int.min
    }
}
