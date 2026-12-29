/// Actor-isolated call counter. Thread-safe capture for @Sendable handler closures.
package actor CallCounter {
    package private(set) var count = 0
    package init() {}
    package func increment() { count += 1 }
}
