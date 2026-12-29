// EpochReenrollFaults.swift
//
// The fault switch EpochReenrollFaultStorage consults in EnableEpochReenrollmentTests.

/// Counts and fails the transactional `_ck_outbox` deletes that `remintAll` makes.
/// The first `passingDeletes` of them succeed, so a remint can fail after some
/// entries have been re-minted.
actor EpochReenrollFaults {
    private var armed = false
    private var passingDeletes = 0

    func arm(passingDeletes: Int) {
        armed = true
        self.passingDeletes = passingDeletes
    }

    func transactionalOutboxDeleteFault() -> (any Error)? {
        guard armed else { return nil }
        if passingDeletes > 0 {
            passingDeletes -= 1
            return nil
        }
        return EpochReenrollRemintFault()
    }
}
