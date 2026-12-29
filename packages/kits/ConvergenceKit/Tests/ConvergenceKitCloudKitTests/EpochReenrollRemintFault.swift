// EpochReenrollRemintFault.swift
//
// The fault EpochReenrollFaultStorage throws in EnableEpochReenrollmentTests.

/// The error the transactional outbox delete throws when the fault fires.
struct EpochReenrollRemintFault: Error, Sendable {}
