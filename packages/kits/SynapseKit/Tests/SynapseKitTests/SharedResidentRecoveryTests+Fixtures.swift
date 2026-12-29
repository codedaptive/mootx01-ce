// SharedResidentRecoveryTests+Fixtures.swift
//
// Members of SharedResidentRecoveryTests that are not tests.

extension SharedResidentRecoveryTests {
    /// The recovery cases name `RecoveryLatch` as `Latch`. The shadow mutation
    /// cases' `Latch` (open and wait) is a different type in the same module;
    /// this member alias wins lookup inside this suite.
    typealias Latch = RecoveryLatch
}
