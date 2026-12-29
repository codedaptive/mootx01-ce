import ServingLib

package actor StandInSleeper: ServingSleeper {
    private var values: [Duration] = []

    package init() {}

    package func sleep(for duration: Duration) async throws {
        values.append(duration)
    }

    package func snapshot() -> [Duration] { values }
}
