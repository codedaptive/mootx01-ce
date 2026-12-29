/// Counts the samples this run has handed to IntellectusLib. The flush task adds to it while
/// the teardown reads it, so it is an actor rather than a shared variable.
actor EmittedSampleCounter {
    private(set) var count = 0

    func add(_ samples: Int) {
        count += samples
    }
}
