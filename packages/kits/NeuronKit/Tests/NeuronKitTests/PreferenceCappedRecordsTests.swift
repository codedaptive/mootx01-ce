import Foundation
import Testing
@testable import NeuronKit

@Suite struct PreferenceCappedRecordsTests {
    typealias Record = PreferenceOutcomes.Record

    struct Case: Sendable, CustomStringConvertible {
        let name: String
        let records: [Record]
        let expectedLabels: [String]
        var expectedRecords: [Record]? = nil
        var expectedFirst: Record? = nil
        var expectedLast: Record? = nil

        var description: String { name }
    }

    private static func records(overrides: [Int: (Int, Int)] = [:]) -> [Record] {
        (0...200).map { i in
            let counts = overrides[i] ?? (0, 1)
            return Record(label: String(format: "drawer-%03d", i),
                          endorsements: counts.0, dismissals: counts.1)
        }
    }

    private static let first199Labels = """
        drawer-000 drawer-001 drawer-002 drawer-003 drawer-004 drawer-005 drawer-006 drawer-007 drawer-008 drawer-009
        drawer-010 drawer-011 drawer-012 drawer-013 drawer-014 drawer-015 drawer-016 drawer-017 drawer-018 drawer-019
        drawer-020 drawer-021 drawer-022 drawer-023 drawer-024 drawer-025 drawer-026 drawer-027 drawer-028 drawer-029
        drawer-030 drawer-031 drawer-032 drawer-033 drawer-034 drawer-035 drawer-036 drawer-037 drawer-038 drawer-039
        drawer-040 drawer-041 drawer-042 drawer-043 drawer-044 drawer-045 drawer-046 drawer-047 drawer-048 drawer-049
        drawer-050 drawer-051 drawer-052 drawer-053 drawer-054 drawer-055 drawer-056 drawer-057 drawer-058 drawer-059
        drawer-060 drawer-061 drawer-062 drawer-063 drawer-064 drawer-065 drawer-066 drawer-067 drawer-068 drawer-069
        drawer-070 drawer-071 drawer-072 drawer-073 drawer-074 drawer-075 drawer-076 drawer-077 drawer-078 drawer-079
        drawer-080 drawer-081 drawer-082 drawer-083 drawer-084 drawer-085 drawer-086 drawer-087 drawer-088 drawer-089
        drawer-090 drawer-091 drawer-092 drawer-093 drawer-094 drawer-095 drawer-096 drawer-097 drawer-098 drawer-099
        drawer-100 drawer-101 drawer-102 drawer-103 drawer-104 drawer-105 drawer-106 drawer-107 drawer-108 drawer-109
        drawer-110 drawer-111 drawer-112 drawer-113 drawer-114 drawer-115 drawer-116 drawer-117 drawer-118 drawer-119
        drawer-120 drawer-121 drawer-122 drawer-123 drawer-124 drawer-125 drawer-126 drawer-127 drawer-128 drawer-129
        drawer-130 drawer-131 drawer-132 drawer-133 drawer-134 drawer-135 drawer-136 drawer-137 drawer-138 drawer-139
        drawer-140 drawer-141 drawer-142 drawer-143 drawer-144 drawer-145 drawer-146 drawer-147 drawer-148 drawer-149
        drawer-150 drawer-151 drawer-152 drawer-153 drawer-154 drawer-155 drawer-156 drawer-157 drawer-158 drawer-159
        drawer-160 drawer-161 drawer-162 drawer-163 drawer-164 drawer-165 drawer-166 drawer-167 drawer-168 drawer-169
        drawer-170 drawer-171 drawer-172 drawer-173 drawer-174 drawer-175 drawer-176 drawer-177 drawer-178 drawer-179
        drawer-180 drawer-181 drawer-182 drawer-183 drawer-184 drawer-185 drawer-186 drawer-187 drawer-188 drawer-189
        drawer-190 drawer-191 drawer-192 drawer-193 drawer-194 drawer-195 drawer-196 drawer-197 drawer-198
        """.split(whereSeparator: \.isWhitespace).map(String.init)

    static let cases: [Case] = [
        Case(
            name: "under cap unchanged",
            records: [
                Record(label: "drawer-000", endorsements: 5, dismissals: 0),
                Record(label: "drawer-001", endorsements: 0, dismissals: 0),
                Record(label: "drawer-002", endorsements: 1, dismissals: 9)
            ],
            expectedLabels: ["drawer-000", "drawer-001", "drawer-002"],
            expectedRecords: [
                Record(label: "drawer-000", endorsements: 5, dismissals: 0),
                Record(label: "drawer-001", endorsements: 0, dismissals: 0),
                Record(label: "drawer-002", endorsements: 1, dismissals: 9)
            ]
        ),
        Case(name: "over cap tie by label", records: records(),
             expectedLabels: first199Labels + ["drawer-199"]),
        Case(name: "higher score kept", records: records(overrides: [200: (1, 1)]),
             expectedLabels: first199Labels + ["drawer-200"],
             expectedLast: Record(label: "drawer-200", endorsements: 1, dismissals: 1)),
        Case(name: "output label ordered", records: records(overrides: [150: (3, 0), 7: (0, 2)]),
             expectedLabels: first199Labels + ["drawer-199"]),
        Case(name: "saturating sum", records: records(overrides: [0: (Int.max, 1)]),
             expectedLabels: first199Labels + ["drawer-199"],
             expectedFirst: Record(label: "drawer-000", endorsements: Int.max, dismissals: 1))
    ]

    @Test(arguments: cases)
    func cappedRecordsCases(_ testCase: Case) {
        let result = PreferenceOutcomes.cappedRecords(testCase.records)
        #expect(result.map(\.label) == testCase.expectedLabels)
        if let expectedRecords = testCase.expectedRecords {
            #expect(result == expectedRecords)
        }
        if let expectedFirst = testCase.expectedFirst {
            #expect(result.first == expectedFirst)
        }
        if let expectedLast = testCase.expectedLast {
            #expect(result.last == expectedLast)
        }
    }
}
