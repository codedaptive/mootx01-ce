import ConvergenceKit

actor LifecycleDoneFlag {
    private(set) var done = false
    func finish() { done = true }
}

