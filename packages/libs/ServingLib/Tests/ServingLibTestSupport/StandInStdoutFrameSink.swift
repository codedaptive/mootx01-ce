import Foundation
import ServingLib

package actor StandInStdoutFrameSink: StdoutFrameSink {
    private var values: [Data] = []

    package init() {}

    package func write(_ bytes: Data) async {
        values.append(bytes)
    }

    package func snapshot() -> [Data] { values }
}
